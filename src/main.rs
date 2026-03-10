#[path = "lib.rs"]
pub mod lib_module;
pub use lib_module as lib;

use crate::lib::{Config, run};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let config = Config::build(&args).unwrap();
    if let Err(e) = run(config) {
        eprintln!("Application error: {}", e);
        std::process::exit(1);
    }
}
