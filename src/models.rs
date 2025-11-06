use std::cmp::PartialEq;
use std::collections::VecDeque;
use std::future::pending;
use std::sync::{Arc, RwLock};
use std::sync::atomic::AtomicBool;
use std::thread::JoinHandle;
use serde::Deserialize;
use std::process::Command;

#[derive(Debug, Clone)]
pub enum State {
    Pending,
    Processing,
    Completed,
    Failed,
    Dead,
}
#[derive(Debug, Clone)]
pub struct Jobs {
    pub id: String,
    pub command: String,
    pub state: State,
    pub attempts: u8,
    pub max_retries: u8,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Job_ {
    pub id: String,
    pub command: String
}

#[derive(Debug, Clone)]
pub struct Queue {
    pub jobs: Arc<RwLock<VecDeque<Jobs>>>, // where status will be in pending or failed or processing
    pub dead_letter_queue: Arc<RwLock<VecDeque<Jobs>>>, // where status will be in dead
    pub completed_jobs: Arc<RwLock<VecDeque<Jobs>>>, // completed jobs
    pub max_retries: u8,
    pub stop: Arc<AtomicBool<>>,
}

impl Queue {
    pub fn new() -> Self {
        Queue {
            jobs: Arc::new(RwLock::new(VecDeque::new())),
            dead_letter_queue: Arc::new(RwLock::new(VecDeque::new())),
            completed_jobs: Arc::new(RwLock::new(VecDeque::new())),
            max_retries: 3,
            stop: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn update_max_retries(&mut self,max_retries: u8) {
        self.max_retries = max_retries;
    }

    pub fn enqueue(&mut self, job: Jobs) {
        {
            self.jobs.write().unwrap().push_back(job);
            println!("Job enqueued successfully") ;
        }
    }

    pub fn start_threads(&mut self, no_of_threads: u8) -> Vec<JoinHandle<()>> {
        let mut list_worker_threads = Vec::new();
        for x in 0..no_of_threads {
            let new_self = self.clone() ;
            let handle = std::thread::spawn(move || {
                // here we execute the commands
                while !new_self.stop.load(std::sync::atomic::Ordering::Relaxed) {
                    {
                        let front_value = new_self.jobs.write().unwrap().pop_front();

                        if let Some(front_value) = front_value {
                            // here we are going to execute the command and update the state based on that
                            let output = Command::new("sh")
                                .arg("-c")
                                .arg(front_value.command.trim().to_string())
                                .output()
                                .expect("failed to execute process");
                            let output = String::from_utf8(output.stdout).unwrap();
                            println!("Output: {} and length of the output was {}", output, output.len());

                            if output.contains("failed") || output.contains("error") || output.contains("not exists"){
                                // we are going to update the state field and updatedAt
                                let mut value = front_value.clone() ;
                                if value.attempts >= value.max_retries {
                                    value.state = State::Dead ;
                                    value.updated_at = chrono::Utc::now().to_string();
                                    new_self.dead_letter_queue.write().unwrap().push_back(value);
                                }else{
                                    value.state = State::Failed ;
                                    value.updated_at = chrono::Utc::now().to_string();
                                    value.attempts += 1 ;
                                    new_self.jobs.write().unwrap().push_back(value);
                                }
                                println!("{} job failed", front_value.command) ;
                            }else {
                                let mut value = front_value.clone();
                                value.state = State::Completed;
                                value.updated_at = chrono::Utc::now().to_string();
                                new_self.completed_jobs.write().unwrap().push_back(value);
                            }

                        }
                    }
                }
            }) ;
            list_worker_threads.push(handle);
        }
        list_worker_threads
    }

    pub fn get_dead_letter_queue(&self) -> VecDeque<Jobs> {
        self.dead_letter_queue.read().unwrap().clone()
    }

    pub fn get_pending_or_failed_jobs(&self, pending: bool, processing: bool) -> VecDeque<Jobs> {
        let values = self.jobs.read().unwrap() ;
        let mut jobs = VecDeque::new();
        for value in values.iter() {
            let value = value.clone();
            if pending  {
                match value.state {
                    State::Pending => jobs.push_back(value),
                    _ => {}
                }
            }else if processing {
                match value.state {
                    State::Processing => jobs.push_back(value),
                    _ => {}
                }
            }else {
                match value.state {
                    State::Failed => jobs.push_back(value),
                    _ => {}
                }
            }
        }
        jobs
    }

    pub fn retry_dead_job(&mut self, job_id: String) {
        {
            let mut queue = self.dead_letter_queue.write().unwrap() ;
            let mut index = 0 ;
            for value in queue.iter() {
                if value.id == job_id {
                    {
                        let mut value = value.clone();
                        value.state = State::Pending;
                        value.attempts = 0;
                        value.updated_at = chrono::Utc::now().to_string();
                        self.jobs.write().unwrap().push_back(value);
                    }
                    queue.remove(index);
                    return
                }
                index += 1 ;
            }
        }
    }

    pub fn all_jobs(&self) -> VecDeque<Jobs> {
        println!("Includes all state jobs");
        let mut jobs = self.jobs.read().unwrap().clone() ;
        jobs.append(&mut self.dead_letter_queue.read().unwrap().clone());
        jobs.append(&mut self.completed_jobs.read().unwrap().clone());
        jobs
    }

}