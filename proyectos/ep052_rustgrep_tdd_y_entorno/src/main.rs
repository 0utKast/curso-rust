use std::env;
use std::process;

use rustgrep::Config;

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("Error de argumentos: {err}");
        eprintln!("Uso: rustgrep [-i|-s] [-n] [-c] [-m] [--] <patron> <archivo>");
        process::exit(1);
    });

    if let Err(err) = rustgrep::run(&config) {
        eprintln!("Error de aplicacion: {err}");
        process::exit(1);
    }
}
