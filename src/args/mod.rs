use clap::Parser;

use crate::cmd_type::CmdType::{self, Remove, Add, ViewDashboard};

#[derive(Parser)]
#[command(
    name = "HapooToDo",
    version = env!("CARGO_PKG_VERSION"),
    author = "hapooisluv",
    about = "todo shi", 
    long_about = None)]
pub struct Args {
    cmd: String
}

impl Args  {
    pub fn get_cmd_str(&self) -> &str {
        self.cmd.as_str()
    }
}

impl From<&str> for CmdType {
    fn from(value: &str) -> Self {
        match value {
            "add" => Add,
            "rm" => Remove,
            _ => ViewDashboard
        }
    }
}


