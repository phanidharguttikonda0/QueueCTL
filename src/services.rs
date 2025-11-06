use crate::models::Queue;

pub fn decode_command(command: String, mut queue: &mut Queue) {
    if command.contains("enqueue") {
        // we are going to enqueue a job
    }else if command.contains("status") {
        // we are going to get the status of all jobs
    }else if command.contains("list --state") {
        // here we are going to return the jobs with those states
    }else if command.contains("dlq list") {
        // we are going to return all the jobs in the dead letter queue
    }else if command.contains("dlq retry") {
        // we are going to retry the jobs with a specified job-id
        // we are going to enqueue from the dead letter queue and add it to the queue
    }else if command.contains("set max-retries") {
        // we are going to set max retries for a job, need to retry from command
        queue.update_max_retries(10);
    }else if command.contains("worker start") {
        // how many threads need to be started?
    }else if command.contains("worker stop") {
        // going to stop all the worker threads that are running in the background
    }else{
        println!("Invalid command, Enter a valid command") ;
    }
}