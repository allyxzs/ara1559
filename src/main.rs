
use ara1559::{core, grafico, web};
use std::process::ExitCode;
fn lang(args: &[String]) -> &str {
    for w in args.windows(2) { if w[0] == "--lang" && (w[1] == "pt" || w[1] == "es") { return if w[1] == "pt" { "pt" } else { "es" }; } }
    "en"
}
fn print_summary(s: &core::Summary, lang: &str) {
    let title = match lang { "pt" => "Checklist Jurídico da Pequena Empresa", "es" => "Lista Legal de la Pequeña Empresa", _ => "Small Business Legal Checklist" };
    println!("ARA 1559 — {title} (demo, 2026-12-18)");
    for r in &s.rows { println!("- {:<28} {}", r.title, r.detail); }
    println!("score {}/100 · {} · {}", s.score, s.headline, s.kpi_values.join(" · "));
    for w in &s.warnings { println!("⚠ {w}"); }
}
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = lang(&args);
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => { println!("ara1559 1.0.0"); ExitCode::SUCCESS }
        "demo" => { print_summary(&core::demo(), lang); ExitCode::SUCCESS }
        "checklist" => {
            let Some(path) = args.get(1) else { eprintln!("usage: ara1559 checklist exemplo/obligations.json"); return ExitCode::from(2); };
            let raw = match std::fs::read_to_string(path) { Ok(r) => r, Err(e) => { eprintln!("{e}"); return ExitCode::FAILURE; } };
            match ara1559::json::parse(&raw).and_then(|v| core::analyze(&v)) {
                Ok(s) => { print_summary(&s, lang); ExitCode::SUCCESS }
                Err(e) => { eprintln!("{e}"); ExitCode::FAILURE }
            }
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            let svg = grafico::chart_svg("ARA 1559 — Small Business Legal Checklist", "#fbbf24", &core::demo());
            match std::fs::write(out, svg) { Ok(()) => { println!("wrote {out}"); ExitCode::SUCCESS }
                Err(e) => { eprintln!("{e}"); ExitCode::FAILURE } }
        }
        "serve" => match web::serve() { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("{e}"); ExitCode::FAILURE } },
        _ => { eprintln!("commands: demo | checklist <file.json> | grafico [out.svg] | serve | --version  [--lang en|pt|es]"); ExitCode::from(2) }
    }
}
