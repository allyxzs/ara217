
// Parser/serializador JSON mínimo (só std), suficiente para a entrada do agente.
#[derive(Clone, Debug, PartialEq)]
pub enum Valor { Nulo, Bool(bool), Num(f64), Texto(String), Lista(Vec<Valor>), Objeto(Vec<(String, Valor)>) }
impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        if let Valor::Objeto(pares) = self { pares.iter().find(|(k, _)| k == chave).map(|(_, v)| v) } else { None }
    }
    pub fn texto(&self) -> &str { if let Valor::Texto(s) = self { s } else { "" } }
    pub fn num(&self) -> f64 { if let Valor::Num(n) = self { *n } else { 0.0 } }
    pub fn lista(&self) -> &[Valor] { if let Valor::Lista(l) = self { l } else { &[] } }
}
pub fn escapar(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}
struct P<'a> { b: &'a [u8], i: usize }
impl<'a> P<'a> {
    fn ws(&mut self) { while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\n' | b'\r' | b'\t') { self.i += 1; } }
    fn valor(&mut self) -> Result<Valor, String> {
        self.ws();
        match self.b.get(self.i) {
            Some(b'{') => { self.i += 1; let mut pares = Vec::new(); self.ws();
                if self.b.get(self.i) == Some(&b'}') { self.i += 1; return Ok(Valor::Objeto(pares)); }
                loop { self.ws(); let k = match self.valor()? { Valor::Texto(s) => s, _ => return Err("chave esperada".into()) };
                    self.ws(); if self.b.get(self.i) != Some(&b':') { return Err("':' esperado".into()); } self.i += 1;
                    let v = self.valor()?; pares.push((k, v)); self.ws();
                    match self.b.get(self.i) { Some(b',') => self.i += 1, Some(b'}') => { self.i += 1; break; } _ => return Err("',' ou '}' esperado".into()) } }
                Ok(Valor::Objeto(pares)) }
            Some(b'[') => { self.i += 1; let mut itens = Vec::new(); self.ws();
                if self.b.get(self.i) == Some(&b']') { self.i += 1; return Ok(Valor::Lista(itens)); }
                loop { itens.push(self.valor()?); self.ws();
                    match self.b.get(self.i) { Some(b',') => self.i += 1, Some(b']') => { self.i += 1; break; } _ => return Err("',' ou ']' esperado".into()) } }
                Ok(Valor::Lista(itens)) }
            Some(b'"') => Ok(Valor::Texto(self.texto()?)),
            Some(b't') => { self.espera("true")?; Ok(Valor::Bool(true)) }
            Some(b'f') => { self.espera("false")?; Ok(Valor::Bool(false)) }
            Some(b'n') => { self.espera("null")?; Ok(Valor::Nulo) }
            Some(_) => { let ini = self.i;
                while self.i < self.b.len() && matches!(self.b[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') { self.i += 1; }
                std::str::from_utf8(&self.b[ini..self.i]).unwrap_or("").parse::<f64>().map(Valor::Num).map_err(|_| "número inválido".to_string()) }
            None => Err("fim inesperado".into()),
        }
    }
    fn espera(&mut self, lit: &str) -> Result<(), String> {
        if self.b[self.i..].starts_with(lit.as_bytes()) { self.i += lit.len(); Ok(()) } else { Err(format!("esperado {lit}")) }
    }
    fn texto(&mut self) -> Result<String, String> {
        self.i += 1; let mut out = String::new();
        loop {
            match self.b.get(self.i) {
                None => return Err("texto não fechado".into()),
                Some(b'"') => { self.i += 1; return Ok(out); }
                Some(b'\\') => { self.i += 1; match self.b.get(self.i) {
                    Some(b'n') => out.push('\n'), Some(b't') => out.push('\t'), Some(b'r') => out.push('\r'),
                    Some(b'u') => { let hex = std::str::from_utf8(self.b.get(self.i + 1..self.i + 5).unwrap_or(&[])).unwrap_or("0");
                        let n = u32::from_str_radix(hex, 16).unwrap_or(0xfffd);
                        out.push(char::from_u32(n).unwrap_or('\u{fffd}')); self.i += 4; }
                    Some(c) => out.push(*c as char), None => return Err("escape incompleto".into()),
                } self.i += 1; }
                Some(_) => { let resto = std::str::from_utf8(&self.b[self.i..]).map_err(|_| "utf-8 inválido")?;
                    let c = resto.chars().next().unwrap(); out.push(c); self.i += c.len_utf8(); }
            }
        }
    }
}
pub fn analisar_json(s: &str) -> Result<Valor, String> {
    let mut p = P { b: s.as_bytes(), i: 0 };
    let v = p.valor()?; p.ws();
    if p.i != p.b.len() { return Err("conteúdo extra após o JSON".into()); }
    Ok(v)
}
