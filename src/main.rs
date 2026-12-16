
use ara217::grafico::grafico_svg;
use ara217::nucleo::{demo_grupo, ler_grupo, relatorio};
use ara217::web::iniciar;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("versao") => { println!("ara217 1.0.0"); ExitCode::SUCCESS }
        Some("demo") => { print!("{}", relatorio(&demo_grupo())); ExitCode::SUCCESS }
        Some("analisar") => {
            let Some(arq) = args.get(1) else { eprintln!("uso: ara217 analisar <grupo.json>"); return ExitCode::FAILURE; };
            match std::fs::read_to_string(arq).map_err(|e| e.to_string()).and_then(|t| ler_grupo(&t)) {
                Ok(g) => { print!("{}", relatorio(&g)); ExitCode::SUCCESS }
                Err(e) => { eprintln!("erro: {e}"); ExitCode::FAILURE }
            }
        }
        Some("grafico") => {
            let svg = grafico_svg();
            match args.get(1) {
                Some(destino) => match std::fs::write(destino, &svg) {
                    Ok(()) => { println!("gráfico escrito em {destino}"); ExitCode::SUCCESS }
                    Err(e) => { eprintln!("erro: {e}"); ExitCode::FAILURE }
                },
                None => { print!("{svg}"); ExitCode::SUCCESS }
            }
        }
        Some("serve") => {
            match iniciar(2170) {
                Ok((porta, handle)) => { println!("ARA 217 em http://127.0.0.1:{porta} (Ctrl+C para parar)"); let _ = handle.join(); ExitCode::SUCCESS }
                Err(e) => { eprintln!("erro ao subir o servidor: {e}"); ExitCode::FAILURE }
            }
        }
        _ => { println!("ARA 217 — Grupos de Estudo\nuso: ara217 <demo|analisar <grupo.json>|grafico [destino.svg]|serve|--version>"); ExitCode::SUCCESS }
    }
}
