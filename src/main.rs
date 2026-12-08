#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! sigmaos-a11y — accessibility stack CLI.
//!
//! Usage:
//!   sigmaos-a11y status    # bus + procs + env summary
//!   sigmaos-a11y audit     # findings
//!   sigmaos-a11y score     # 0-100 readiness
//!   sigmaos-a11y env       # a11y env vars

use desktop_accessibility as lib;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str).unwrap_or("status") {
        "status" => {
            println!(
                "bus:      {}",
                if lib::a11y_bus_present() {
                    "present"
                } else {
                    "absent"
                }
            );
            let procs = lib::running_procs();
            println!(
                "procs:    {}",
                if procs.is_empty() {
                    "none".into()
                } else {
                    procs.join(", ")
                }
            );
            let env = lib::inspect_env();
            println!("gtk atk-bridge: {}", env.gtk_modules_has_atk_bridge);
            println!("no_at_bridge:   {}", env.no_at_bridge_set);
            println!("qt a11y:        {}", env.qt_a11y_enabled);
            println!("score:    {}/100", lib::score());
            ExitCode::SUCCESS
        }
        "audit" => {
            let a = lib::audit();
            if a.is_empty() {
                println!("a11y stack OK");
                ExitCode::SUCCESS
            } else {
                for f in &a {
                    println!("FINDING {f}");
                }
                ExitCode::FAILURE
            }
        }
        "score" => {
            println!("{}", lib::score());
            ExitCode::SUCCESS
        }
        "env" => {
            let env = lib::inspect_env();
            for (k, v) in &env.vars {
                println!("{k}={v}");
            }
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("usage: sigmaos-a11y <status|audit|score|env>");
            ExitCode::from(2)
        }
    }
}
