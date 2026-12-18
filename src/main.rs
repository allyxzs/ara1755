use ara1755::grafico::grafico_svg;
use ara1755::nucleo::{build, demo_input, parse_input, print_report};
use ara1755::web::serve;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => { println!("ara1755 1.0.0"); ExitCode::SUCCESS }
        Some("demo") => { print_report(&build(demo_input())); ExitCode::SUCCESS }
        Some("score") => {
            let Some(path) = args.get(1) else { eprintln!("usage: ara1755 score <file.json>"); return ExitCode::FAILURE; };
            match std::fs::read_to_string(path) {
                Ok(text) => { print_report(&build(parse_input(&text))); ExitCode::SUCCESS }
                Err(e) => { eprintln!("cannot read {}: {}", path, e); ExitCode::FAILURE }
            }
        }
        Some("grafico") => {
            let svg = grafico_svg();
            match args.get(1) {
                Some(path) => match std::fs::write(path, &svg) {
                    Ok(()) => { println!("wrote {}", path); ExitCode::SUCCESS }
                    Err(e) => { eprintln!("{}", e); ExitCode::FAILURE }
                },
                None => { print!("{}", svg); ExitCode::SUCCESS }
            }
        }
        Some("serve") => match serve() { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("{}", e); ExitCode::FAILURE } },
        _ => { eprintln!("usage: ara1755 <demo|score <file.json>|grafico [out.svg]|serve|--version>"); ExitCode::FAILURE }
    }
}
