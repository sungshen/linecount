pub(crate) use clap::Parser;

#[derive(Parser)]
pub(crate) struct CLI{
   pub path: String,
}

