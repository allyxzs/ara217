
use crate::nucleo::{demo_grupo, percentual, resumir};
pub fn grafico_svg() -> String {
    let g = demo_grupo();
    let r = resumir(&g);
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"880\" height=\"420\" viewBox=\"0 0 880 420\">\n");
    s.push_str("<rect width=\"880\" height=\"420\" fill=\"#12102e\"/>\n");
    s.push_str("<text x=\"40\" y=\"48\" font-family=\"sans-serif\" font-size=\"24\" font-weight=\"bold\" fill=\"#eef2ff\">ARA 217 — minutos estudados × meta</text>\n");
    s.push_str(&format!("<text x=\"40\" y=\"76\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#a5b4fc\">{} · {} de {} min ({}%)</text>\n", g.nome, r.total, g.meta_minutos, r.progresso_grupo));
    let cores = ["#818cf8", "#a3e635", "#38bdf8", "#f472b6"];
    for (i, m) in r.ordenados.iter().enumerate() {
        let y = 120 + i * 68;
        let larg_meta = 560;
        let larg = (m.minutos.min(m.meta) * larg_meta / m.meta) as i64;
        s.push_str(&format!("<text x=\"40\" y=\"{}\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#eef2ff\">{}</text>\n", y + 20, m.nome));
        s.push_str(&format!("<rect x=\"160\" y=\"{}\" width=\"{}\" height=\"26\" rx=\"13\" fill=\"#26225c\"/>\n", y, larg_meta));
        s.push_str(&format!("<rect x=\"160\" y=\"{}\" width=\"{}\" height=\"26\" rx=\"13\" fill=\"{}\"/>\n", y, larg, cores[i % cores.len()]));
        s.push_str(&format!("<text x=\"736\" y=\"{}\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#eef2ff\">{}%</text>\n", y + 20, percentual(m)));
    }
    s.push_str("</svg>\n");
    s
}
