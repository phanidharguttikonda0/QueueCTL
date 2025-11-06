use std::thread::JoinHandle;
use crate::models::{Job_, Jobs, Queue, State};
use chrono::Utc;
pub fn decode_command(command: String, queue: &mut Queue)  -> Option<Vec<JoinHandle<()>>>{
    if command.contains("enqueue") {
        // we are going to enqueue a job
        let job = command.trim().split("enqueue").collect::<Vec<&str>>()[1].trim();
        let job = job.trim().to_string();
        println!("Job is {}", job) ;
        let job: Job_ = serde_json::from_str(&job).unwrap();
        // let's get the retries
        let max_retries = queue.max_retries ; // default is 3
        queue.enqueue(Jobs {
            id: job.id,
            command: job.command,
            state: State::Pending,
            attempts: 0,
            max_retries,
            created_at: Utc::now().to_string(),
            updated_at: Utc::now().to_string(),
        }) ;
        None
    }else if command.contains("status") {
        // we are going to get the status of all jobs
        let jobs = queue.all_jobs() ;
        println!("All jobs are here {:?}", jobs) ;
        None
    }else if command.contains("list --state") {
        // here we are going to return the jobs with those states
        let state = command.trim().split("--state").collect::<Vec<&str>>()[1].trim();
        let state = state.trim().to_string();
        println!("State is {}", state) ;
        if state == "pending" {
            let pending_queues= queue.get_pending_or_failed_jobs(true, false) ;
            println!("Pending queues are {:?}", pending_queues) ;
        }else if state == "processing" {
            let processing_queues = queue.get_pending_or_failed_jobs(false, true) ;
            println!("Processing queues are {:?}", processing_queues) ;
        }else if state == "dead" {
            let dead_queues = queue.get_dead_letter_queue() ;
            println!("Dead queues are {:?}", dead_queues) ;
        }else if state == "failed" {
            let failed_queues = queue.get_pending_or_failed_jobs(false, false) ;
            println!("Failed queues are {:?}", failed_queues) ;
        }else{
            println!("Invalid state, Enter a valid state") ;
        }
        None
    }else if command.contains("dlq list") {
        // we are going to return all the jobs in the dead letter queue
        println!("Dead letter queue is {:?}", queue.get_dead_letter_queue()) ;
        None
    }else if command.contains("dlq retry") {
        // we are going to retry the jobs with a specified job-id
        // we are going to enqueue from the dead letter queue and add it to the queue
        let job_id = command.trim().split("retry").collect::<Vec<&str>>()[1].trim();
        let job_id = job_id.trim().to_string();
        println!("Job id is {}", job_id) ;
        queue.retry_dead_job(job_id) ;
        None
    }else if command.contains("set max-retries") {
        // we are going to set max retries for a job, need to retry from command
        queue.update_max_retries(10);
        None
    }else if command.contains("worker start") {
        // how many threads need to be started?
        let handles_ = queue.start_threads(10);
        Some(handles_)
    }else if command.contains("worker stop") {
        // going to stop all the worker threads that are running in the background
        println!("Stopping all the worker threads") ;
        queue.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        println!("All the worker threads stopped") ;
        None
    }else{
        println!("Invalid command, Enter a valid command") ;
        None
    }
}