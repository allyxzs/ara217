
use crate::json::escapar;
use crate::nucleo::{demo_grupo, ler_grupo, resultado_json};
use crate::pagina::pagina;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread::JoinHandle;

pub fn iniciar(porta: u16) -> std::io::Result<(u16, JoinHandle<()>)> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    let porta_real = listener.local_addr()?.port();
    let handle = std::thread::spawn(move || {
        for fluxo in listener.incoming() {
            if let Ok(mut s) = fluxo { atender(&mut s); }
        }
    });
    Ok((porta_real, handle))
}
fn responder(s: &mut std::net::TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resp = format!("HTTP/1.1 {status}\r\nContent-Type: {tipo}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}", corpo.len());
    let _ = s.write_all(resp.as_bytes());
}
fn atender(s: &mut std::net::TcpStream) {
    let mut buf = vec![0u8; 65536];
    let n = s.read(&mut buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&buf[..n]).to_string();
    let mut partes = req.splitn(2, "\r\n\r\n");
    let cab = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let linha = cab.lines().next().unwrap_or("");
    let mut it = linha.split_whitespace();
    let metodo = it.next().unwrap_or("");
    let caminho = it.next().unwrap_or("");
    match (metodo, caminho) {
        ("GET", "/api/health") => responder(s, "200 OK", "application/json", "{\"ok\":true,\"agente\":\"ara217\",\"porta\":2170}"),
        ("GET", "/api/demo") => responder(s, "200 OK", "application/json", &resultado_json(&demo_grupo())),
        ("POST", "/api/analisar") => match ler_grupo(corpo) {
            Ok(g) => responder(s, "200 OK", "application/json", &resultado_json(&g)),
            Err(e) => responder(s, "400 Bad Request", "application/json", &format!("{{\"erro\":\"{}\"}}", escapar(&e))),
        },
        ("GET", "/") => responder(s, "200 OK", "text/html", &pagina()),
        _ => responder(s, "404 Not Found", "application/json", "{\"erro\":\"rota não encontrada\"}"),
    }
}
