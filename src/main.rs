mod conf;
mod server;
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    let config_obj: conf::Config = conf::Config::build(&args).unwrap_or_else(|err| {
        println!("failed to build config {}", err);
        process::exit(-1);
    });

    let server_obj: server::Server = server::Server::new(config_obj);
    server_obj.run().unwrap_or_else(|err| {
        println!("Application error: {}", err);
        process::exit(1);
    });
}
