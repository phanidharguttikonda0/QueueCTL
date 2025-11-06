use std::collections::VecDeque;
use std::sync::{Arc, RwLock};

#[derive(Debug)]
pub enum State {
    Pending,
    Processing,
    Completed,
    Failed,
    Dead,
}
#[derive(Debug)]
pub struct Jobs {
    pub id: String,
    pub command: String,
    pub state: State,
    pub attempts: u8,
    pub max_retries: u8,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug)]
pub struct Queue {
    pub jobs: Arc<RwLock<VecDeque<Jobs>>>,
    pub dead_letter_queue: Arc<RwLock<VecDeque<Jobs>>>,
    pub max_retries: u8,
}

impl Queue {
    pub fn new() -> Self {
        Queue {
            jobs: Arc::new(RwLock::new(VecDeque::new())),
            dead_letter_queue: Arc::new(RwLock::new(VecDeque::new())),
            max_retries: 3,
        }
    }

    pub fn update_max_retries(&mut self,max_retries: u8) {
        self.max_retries = max_retries;
    }

    pub fn enqueue(&mut self, job: Jobs) {
        {
            self.jobs.write().unwrap().push_back(job);
        }
    }


}