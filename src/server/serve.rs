use crate::{conf, server::search::Searcher};
use std::error::Error;

pub struct Server {
    pub searcher: Searcher,
}

impl Server {
    pub fn new(config: conf::Config) -> Server {
        Server {
            searcher: Searcher::new(config.content),
        }
    }
    pub fn run(&self, query: String) -> Result<(String), Box<dyn Error>> {
        let result: String = self.searcher.find(query);
        Ok(result)
    }
}
