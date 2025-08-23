use std::{clone, error::Error, fs};

#[derive(Clone)]
pub struct Config {
    pub file_path: String,
    pub content: String,
}

impl Config {
    pub fn build(args: &[String]) -> Result<Config, Box<dyn Error>> {
        if args.len() < 3 {
            return Err("not enough arguments".to_owned().into());
        }
        let mut config = Config {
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
