mod cli;
mod config;
mod runner;
mod fs;
mod counter;
mod error;

use crate::cli::CLI;
use crate::config::Config;
use crate::runner::Runner;
use crate::fs::walker::Walker;
use crate::fs::reader::Reader;
use crate::counter::line::Line;
use crate::error::Error;
use clap::Parser;

fn main(){
    let cli = CLI::parse();
    let config = Config::new(cli);
    match Runner(config){
        Err(Error::A) => println!("Error1"),
        Err(Error::B) => println!("Error2"),
        Err(Error::C) => println!("Error3"),
        Ok(x) => println!("{}",x),
    }
}
