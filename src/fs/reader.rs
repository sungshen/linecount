use std::fs;

pub(crate) fn  Reader(path:&str) -> String {
    fs::read_to_string(path).unwrap()
}
