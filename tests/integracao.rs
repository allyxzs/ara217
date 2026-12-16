
use ara217::grafico::grafico_svg;
use ara217::nucleo::{demo_grupo, ler_grupo, mascarar, relatorio, resultado_json, resumir};
use std::io::{Read, Write};

#[test]
fn demo_totais_e_pomodoro() {
    let g = demo_grupo();
    let r = resumir(&g);
    assert_eq!(r.total, 900);
    assert_eq!(r.progresso_grupo, 75);
    assert_eq!(r.foco_total, 100);
    assert_eq!(r.duracao_sessao, 115);
    assert_eq!(r.precisa_apoio, vec!["Diego".to_string()]);
    assert_eq!(r.tutores, vec!["Clara".to_string()]);
    assert_eq!(r.ordenados[0].nome, "Clara");
}
#[test]
fn relatorio_e_json_deterministicos() {
    assert_eq!(relatorio(&demo_grupo()), relatorio(&demo_grupo()));
    assert_eq!(resultado_json(&demo_grupo()), resultado_json(&demo_grupo()));
    assert!(relatorio(&demo_grupo()).contains("900 de 1200 min (75%"));
}
#[test]
fn grafico_deterministico() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("Clara"));
}
#[test]
fn segredo_mascarado() {
    assert_eq!(mascarar("token=abc123 fim"), "token=•••• fim");
    assert_eq!(mascarar("Bearer xyz-segredo"), "Bearer ••••");
    assert!(!relatorio(&demo_grupo()).contains("demo-segredo"));
    assert!(!resultado_json(&demo_grupo()).contains("demo-segredo"));
}
#[test]
fn entrada_invalida() {
    assert!(ler_grupo("{}").is_err());
    assert!(ler_grupo("não é json").is_err());
    assert!(ler_grupo(r#"{"membros":[{"nome":"Ana","minutos":10,"meta":0}]}"#).is_err());
}
fn requisitar(porta: u16, req: &str) -> String {
    let mut s = std::net::TcpStream::connect(("127.0.0.1", porta)).unwrap();
    s.write_all(req.as_bytes()).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    out
}
#[test]
fn servidor_health_demo_post_pagina() {
    let (porta, _h) = ara217::web::iniciar(0).unwrap();
    let health = requisitar(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("\"ok\":true") && health.contains("\"porta\":2170"), "{health}");
    let demo = requisitar(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("\"progresso_grupo\":75"), "{demo}");
    let corpo = r#"{"grupo":"Teste","membros":[{"nome":"Ana","minutos":50,"meta":100,"sessoes":2,"apoios":0}]}"#;
    let post = requisitar(porta, &format!("POST /api/analisar HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{}", corpo.len(), corpo));
    assert!(post.contains("\"total_minutos\":50"), "{post}");
    let pagina = requisitar(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("Pomodoro coletivo") && pagina.contains("Metas em anéis"));
}
