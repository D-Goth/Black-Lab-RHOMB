#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

fn main() -> ExitCode {
    match rhomb::lancer() {
        Ok(()) => ExitCode::SUCCESS,
        Err(erreur) => {
            eprintln!("R.H.O.M.B. : {erreur}");
            ExitCode::FAILURE
        }
    }
}
