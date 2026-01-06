use clap::Parser;
use walkdir::WalkDir;
use std::fs::File;
use std::io::{self, BufRead};

#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    path: String,
    #[arg(short, long, default_value = "rs")]
    ext: String,
}

fn main() {
    let args = Args::parse();
    let mut total = 0;

    for entry in WalkDir::new(args.path) {
        let entry = entry.unwrap();
        if entry.path().is_file() {
            if let Some(ext) = entry.path().extension() {
                if ext.to_str() == Some(&args.ext) {
                    total += count_lines(entry.path());
                }
            }
        }
    }

    println!("Total lines: {}", total);
}

fn count_lines(path: &std::path::Path) -> usize {
    let file = File::open(path).unwrap();
    io::BufReader::new(file).lines().count()
}

