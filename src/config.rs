use crate::cli::CLI;

pub(crate) struct Config {
 pub   path: String,
}

impl Config {
    pub fn new(c:CLI) -> Config {
        Config { path: c.path }
    }
}
