mod models;
mod services;

use std::io;
use std::io::Write;
use std::process::exit;
use crate::services::decode_command;

fn main() {
    let mut command: String = String::new();
    println!("Welcome to QueueCTL") ;
    // here we are going to establish
    let mut queue = models::Queue::new();
    let mut handles = Vec::new();
    loop {
        print!(">> ") ;
        io::stdout().flush().unwrap(); // flush so it appears immediately

        command = String::new();
        io::stdin().read_line(&mut command).expect("Failed to read command");

        if command.trim() == "exit" {
            break;
        }

        // here we are going to add the command to the queue
        match decode_command(command.trim().to_string(), &mut queue) {
            Some(handle) => {
                handles = handle ;
            },
            None => {}
        }
    }
    handles.into_iter().for_each(|handle| {
        handle.join().unwrap();
    })
}
