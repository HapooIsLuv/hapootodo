use std::io;

use clap::Parser;

use crate::{
    args::Args,
    cmd_type::CmdType,
    handle_cmd::{
        handle_add,
        handle_rm,
        handle_view
    }
};

mod args;
mod cmd_type;
mod handle_cmd;

fn main() {
    println!("Hapoo ToDo Ver {0}", env!("CARGO_PKG_VERSION"));
    let args = Args::parse();
    let stdin = io::stdin();
    println!("OK doing: {0}", args.get_cmd_str());
    
    let user_cmd: CmdType = args.get_cmd_str().into();

    match user_cmd {
        CmdType::Add => handle_add(stdin),
        CmdType::Remove => handle_rm(stdin),
        CmdType::ViewDashboard => handle_view(),
    }
}
