
use crate::json::{analisar_json, escapar, Valor};

#[derive(Clone, Debug)]
pub struct Membro { pub nome: String, pub minutos: i64, pub meta: i64, pub sessoes: i64, pub apoios: i64, pub nota: String }
#[derive(Clone, Debug)]
pub struct Grupo { pub nome: String, pub meta_minutos: i64, pub foco: i64, pub pausa: i64, pub ciclos: i64, pub membros: Vec<Membro> }

pub fn mascarar(texto: &str) -> String {
    // Mascara token=/senha=/Bearer <valor> e sequências longas tipo chave.
    let mut out = String::new();
    for palavra in texto.split_inclusive(char::is_whitespace) {
        let limpa = palavra.trim_end();
        let sufixo = &palavra[limpa.len()..];
        let baixo = limpa.to_lowercase();
        let mut feito = false;
        for chave in ["token=", "senha=", "password=", "secret=", "chave="] {
            if let Some(pos) = baixo.find(chave) {
                out.push_str(&limpa[..pos + chave.len()]);
                out.push_str("••••");
                out.push_str(sufixo);
                feito = true;
                break;
            }
        }
        if feito { continue; }
        if baixo == "bearer" { out.push_str(limpa); out.push_str(sufixo); continue; }
        let alnum = limpa.chars().filter(|c| c.is_alphanumeric()).count();
        if limpa.len() >= 24 && alnum >= 20 && !limpa.contains(' ') {
            out.push_str("••••"); out.push_str(sufixo);
        } else { out.push_str(palavra); }
    }
    // Bearer <valor>: mascara a palavra seguinte a "Bearer".
    let mut resultado = String::new();
    let mut anterior_bearer = false;
    for palavra in out.split_inclusive(char::is_whitespace) {
        let limpa = palavra.trim_end();
        if anterior_bearer && !limpa.is_empty() {
            resultado.push_str("••••"); resultado.push_str(&palavra[limpa.len()..]);
            anterior_bearer = false;
        } else {
            anterior_bearer = limpa.eq_ignore_ascii_case("bearer");
            resultado.push_str(palavra);
        }
    }
    resultado
}

fn inteiro(v: Option<&Valor>, padrao: i64) -> i64 { v.map(|x| x.num() as i64).unwrap_or(padrao) }

pub fn ler_grupo(texto: &str) -> Result<Grupo, String> {
    let raiz = analisar_json(texto)?;
    let pom = raiz.get("pomodoro").cloned().unwrap_or(Valor::Nulo);
    let membros = raiz.get("membros").map(|m| m.lista()).unwrap_or(&[]).iter().map(|m| Membro {
        nome: m.get("nome").map(|v| v.texto().to_string()).unwrap_or_default(),
        minutos: inteiro(m.get("minutos"), 0),
        meta: inteiro(m.get("meta"), 0),
        sessoes: inteiro(m.get("sessoes"), 0),
        apoios: inteiro(m.get("apoios"), 0),
        nota: mascarar(m.get("nota").map(|v| v.texto()).unwrap_or("")),
    }).collect::<Vec<_>>();
    if membros.is_empty() { return Err("o grupo precisa de ao menos um membro".into()); }
    if membros.iter().any(|m| m.nome.is_empty() || m.minutos < 0 || m.meta <= 0) {
        return Err("cada membro precisa de nome, minutos >= 0 e meta > 0".into());
    }
    Ok(Grupo {
        nome: raiz.get("grupo").map(|v| v.texto().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| "Grupo de estudo".into()),
        meta_minutos: inteiro(raiz.get("meta_minutos"), membros.iter().map(|m| m.meta).sum()),
        foco: inteiro(pom.get("foco"), 25).max(1),
        pausa: inteiro(pom.get("pausa"), 5).max(0),
        ciclos: inteiro(pom.get("ciclos"), 4).max(1),
        membros,
    })
}

pub fn demo_grupo() -> Grupo {
    ler_grupo(DEMO_JSON).expect("demo válida")
}
pub const DEMO_JSON: &str = r#"{"grupo":"Turma da Madrugada","meta_minutos":1200,"pomodoro":{"foco":25,"pausa":5,"ciclos":4},"membros":[
{"nome":"Ana","minutos":270,"meta":300,"sessoes":9,"apoios":5,"nota":"revisou o resumo com a turma"},
{"nome":"Bruno","minutos":210,"meta":300,"sessoes":7,"apoios":3,"nota":"travou em integrais, pediu ajuda"},
{"nome":"Clara","minutos":300,"meta":300,"sessoes":10,"apoios":6,"nota":"meta batida, virou tutora da semana"},
{"nome":"Diego","minutos":120,"meta":300,"sessoes":4,"apoios":1,"nota":"semana corrida no trabalho token=demo-segredo-123"}
]}"#;

pub struct Resumo {
    pub total: i64, pub progresso_grupo: i64, pub foco_total: i64, pub duracao_sessao: i64,
    pub ordenados: Vec<Membro>, pub precisa_apoio: Vec<String>, pub tutores: Vec<String>,
}
pub fn resumir(g: &Grupo) -> Resumo {
    let total: i64 = g.membros.iter().map(|m| m.minutos).sum();
    let mut ordenados = g.membros.clone();
    ordenados.sort_by(|a, b| {
        let pa = a.minutos * 100 / a.meta; let pb = b.minutos * 100 / b.meta;
        pb.cmp(&pa).then(b.minutos.cmp(&a.minutos)).then(a.nome.cmp(&b.nome))
    });
    Resumo {
        total,
        progresso_grupo: if g.meta_minutos > 0 { total * 100 / g.meta_minutos } else { 0 },
        foco_total: g.foco * g.ciclos,
        duracao_sessao: g.foco * g.ciclos + g.pausa * (g.ciclos - 1),
        precisa_apoio: ordenados.iter().filter(|m| m.minutos * 100 / m.meta < 50).map(|m| m.nome.clone()).collect(),
        tutores: ordenados.iter().filter(|m| m.minutos >= m.meta).map(|m| m.nome.clone()).collect(),
        ordenados,
    }
}
pub fn percentual(m: &Membro) -> i64 { m.minutos * 100 / m.meta }
pub fn ritmo(m: &Membro) -> i64 { if m.sessoes > 0 { m.minutos / m.sessoes } else { 0 } }

pub fn relatorio(g: &Grupo) -> String {
    let r = resumir(g);
    let mut s = String::new();
    s.push_str(&format!("ARA 217 — Grupos de Estudo · {}\n", g.nome));
    s.push_str(&format!("Total estudado: {} de {} min ({}% da meta do grupo)\n", r.total, g.meta_minutos, r.progresso_grupo));
    s.push_str(&format!("Pomodoro coletivo: {} ciclos de {} min de foco + {} min de pausa = {} min de sessão ({} min de foco)\n",
        g.ciclos, g.foco, g.pausa, r.duracao_sessao, r.foco_total));
    s.push_str("Metas por membro (anel de progresso):\n");
    for m in &r.ordenados {
        s.push_str(&format!("  {:<8} {:>3}%  {} de {} min · {} sessões · ritmo {} min/sessão · {} apoios dados{}\n",
            m.nome, percentual(m), m.minutos, m.meta, m.sessoes, ritmo(m), m.apoios,
            if m.nota.is_empty() { String::new() } else { format!(" · {}", m.nota) }));
    }
    if r.precisa_apoio.is_empty() { s.push_str("Apoio mútuo: ninguém abaixo de 50% da meta.\n"); }
    else { s.push_str(&format!("Apoio mútuo: chamar para a próxima sessão — {}.\n", r.precisa_apoio.join(", "))); }
    if !r.tutores.is_empty() { s.push_str(&format!("Tutoria da semana: {} (meta batida).\n", r.tutores.join(", "))); }
    s
}
pub fn resultado_json(g: &Grupo) -> String {
    let r = resumir(g);
    let membros: Vec<String> = r.ordenados.iter().map(|m| format!(
        "{{\"nome\":\"{}\",\"minutos\":{},\"meta\":{},\"percentual\":{},\"sessoes\":{},\"ritmo\":{},\"apoios\":{},\"nota\":\"{}\"}}",
        escapar(&m.nome), m.minutos, m.meta, percentual(m), m.sessoes, ritmo(m), m.apoios, escapar(&m.nota))).collect();
    format!("{{\"grupo\":\"{}\",\"total_minutos\":{},\"meta_minutos\":{},\"progresso_grupo\":{},\"pomodoro\":{{\"foco\":{},\"pausa\":{},\"ciclos\":{},\"foco_total\":{},\"duracao_sessao\":{}}},\"precisa_apoio\":[{}],\"tutores\":[{}],\"membros\":[{}]}}",
        escapar(&g.nome), r.total, g.meta_minutos, r.progresso_grupo, g.foco, g.pausa, g.ciclos, r.foco_total, r.duracao_sessao,
        r.precisa_apoio.iter().map(|n| format!("\"{}\"", escapar(n))).collect::<Vec<_>>().join(","),
        r.tutores.iter().map(|n| format!("\"{}\"", escapar(n))).collect::<Vec<_>>().join(","),
        membros.join(","))
}
