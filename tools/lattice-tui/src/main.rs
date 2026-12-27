//! Lattice — a debloated Linux math trainer.
//! One Rust binary: interactive terminal app (default on a TTY), scriptable
//! CLI, deterministic engines, exercise-data tools and selftests.

mod cli;
mod data;
mod labs;
mod render;
mod store;
mod tui;
mod util;

use std::io::IsTerminal;

pub use lattice_engine::{blitz, exams, linalg, tex};

fn main() {
    // Behave like a good Unix tool when stdout is closed early (e.g. `| head`).
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(real_main(args));
}

fn real_main(args: Vec<String>) -> i32 {
    let (globals, rest) = match cli::parse_globals(args) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {e}");
            eprintln!("Run `lattice help` for usage.");
            return 2;
        }
    };
    if globals.no_color || std::env::var_os("NO_COLOR").is_some() {
        tui::set_color_enabled(false);
    }
    if rest.is_empty() {
        if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
            return match tui::run(&globals) {
                Ok(code) => code,
                Err(e) => {
                    eprintln!("error: {e}");
                    2
                }
            };
        }
        println!("{}", cli::help_text());
        return 0;
    }
    match cli::run(&globals, &rest) {
        Ok(code) => code,
        Err(e) => {
            if globals.json {
                println!("{}", serde_json::json!({"ok": false, "error": e}));
            } else {
                eprintln!("error: {e}");
            }
            2
        }
    }
}
