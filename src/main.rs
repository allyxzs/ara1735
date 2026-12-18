use ara1735::grafico::grafico_svg;
use ara1735::nucleo::{analyze, demo_input, metric_label, parse_input, rec_text, title_text, Report};
use ara1735::web::serve;
use std::process::ExitCode;

fn lang_of(args: &[String]) -> String {
    args.windows(2).find(|w| w[0] == "--lang").map(|w| w[1].clone())
        .filter(|l| ["en", "pt", "es"].contains(&l.as_str())).unwrap_or_else(|| "en".to_string())
}
fn print_report(r: &Report, lang: &str) {
    println!("{}", title_text(lang));
    for (k, v, _) in &r.metrics { println!("{}: {}", metric_label(lang, k), v); }
    let score_word = if lang == "en" { "Score" } else { "Índice" };
    let rec_word = match lang { "pt" => "Recomendação", "es" => "Recomendación", _ => "Recommendation" };
    println!("{}: {:.1}/100", score_word, r.score);
    println!("{}: {}", rec_word, rec_text(lang, r.recommendation));
}
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = lang_of(&args);
    match args.first().map(|x| x.as_str()) {
        Some("--version") | Some("version") => { println!("ara1735 1.0.0"); ExitCode::SUCCESS }
        Some("demo") => { print_report(&analyze(demo_input()), &lang); ExitCode::SUCCESS }
        Some("score") => {
            let Some(path) = args.get(1) else { eprintln!("usage: ara1735 score <file.json>"); return ExitCode::FAILURE; };
            match std::fs::read_to_string(path) {
                Ok(text) => { print_report(&analyze(parse_input(&text)), &lang); ExitCode::SUCCESS }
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
        _ => { eprintln!("usage: ara1735 <demo [--lang en|pt|es]|score <file.json>|grafico [out.svg]|serve|--version>"); ExitCode::FAILURE }
    }
}
