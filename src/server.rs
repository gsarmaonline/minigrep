use crate::conf;
use std::error::Error;

pub struct Server {
    pub config: conf::Config,
}

impl Server {
    pub fn new(config: conf::Config) -> Server {
        Server { config: config }
    }
    pub fn run(&self) -> Result<(), Box<dyn Error>> {
        Ok(())
    }
}
