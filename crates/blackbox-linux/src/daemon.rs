use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use anyhow::Result;
pub struct Daemon {}

impl Daemon {
    pub fn run() -> Result<u8> {
        // TODO use logger
        // TODO use env
        let run = AtomicBool::new(true);
        
        // Spawn socket communicator
        while run.load(Relaxed) {
            
        }
        Ok(0)
    }

    fn spawn_socket() {}
    fn ask_socket() {}
    
}
