use std::{error::Error, fs};

pub struct Config {
    pub query: String,
    pub file_path: String,
    pub content: String,
}

impl Config {
    pub fn build(args: &[String]) -> Result<Config, Box<dyn Error>> {
        if args.len() < 3 {
            return Err("not enough arguments".to_owned().into());
        }
        let mut config = Config {
            query: args[1].clone(),
            file_path: args[2].clone(),
            content: String::new(),
        };
        match config.read_file() {
            Ok(content) => {
                config.content = content;
                return Ok(config);
            }
            Err(error) => {
                println!("couldn't read file {}", error);
                return Err(error);
            }
        }
    }
    fn read_file(&mut self) -> Result<String, Box<dyn Error>> {
        let content = fs::read_to_string(&self.file_path)?;
        Ok(content)
    }
}
