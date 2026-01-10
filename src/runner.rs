use crate::config::Config;
use crate::error::Error;
use crate::fs::reader::Reader;
use crate::counter::line::Line;

use std::fs;

pub fn Runner(c: Config) -> Result<usize,Error>{
    Ok(Walker(&c.path,0))
}

fn Walker(path: &str, mut i: usize) -> usize{

        for y in fs::read_dir(path).unwrap(){
            let entry = y.unwrap().path();

            if entry.is_file(){
                let r = Reader(&entry.to_str().unwrap()); 
                i = i + Line(&r);
            }
            else{
                i = i + Walker(&entry.to_str().unwrap(),0);
            }

            

        }
        i
}
