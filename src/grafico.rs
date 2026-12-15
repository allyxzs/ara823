//! assets/grafico.svg gerado pelo próprio código: a curva de tensão
//! do filme de demonstração com os cues marcados, determinístico
//! byte a byte.

use crate::exemplo::{cues_demo, TITULO_FILME};
use crate::json::escapar;
use crate::nucleo::{fmt1, fmt2, tempo_texto};

pub fn grafico_svg() -> String {
    let cues = cues_demo();
    let (w, h) = (820.0f64, 460.0f64);
    let (x0, x1, y0, y1) = (70.0f64, 780.0f64, 70.0f64, 350.0f64);
    let n = cues.len() as f64;
    let px = |i: usize| x0 + (x1 - x0) * (i as f64 + 0.5) / n;
    let py = |t: f64| y1 - (y1 - y0) * t;
    let mut s = String::new();
    s.push_str(&format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"460\" viewBox=\"0 0 {} {}\">\n", w as i32, h as i32));
    s.push_str("<rect width=\"820\" height=\"460\" fill=\"#141021\"/>\n");
    // Cortina no topo.
    for i in 0..14 {
        let cx = 30.0 + i as f64 * 58.0;
        s.push_str(&format!("<path d=\"M {:.0} 0 q 29 34 58 0 z\" fill=\"#7a1626\"/>\n", cx - 29.0));
    }
    s.push_str(&format!("<text x=\"70\" y=\"58\" font-family=\"Georgia,serif\" font-size=\"24\" fill=\"#f3e5c3\">Curva de tensão — {}</text>\n", escapar(TITULO_FILME)));
    // Grades horizontais 0 / 0,5 / 1,0.
    for t in [0.0f64, 0.5, 1.0] {
        s.push_str(&format!(
            "<line x1=\"{:.0}\" y1=\"{:.1}\" x2=\"{:.0}\" y2=\"{:.1}\" stroke=\"#3a2f55\" stroke-width=\"1\"/>\n<text x=\"{} \" y=\"{:.1}\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"#b9a8d9\" text-anchor=\"end\">{}</text>\n",
            x0, py(t), x1, py(t), (x0 - 8.0) as i32, py(t) + 4.0, fmt1(t)
        ));
    }
    // Área sob a curva + linha.
    let pontos: Vec<String> = cues.iter().enumerate().map(|(i, c)| format!("{:.1},{:.1}", px(i), py(c.tensao))).collect();
    s.push_str(&format!(
        "<polygon points=\"{:.1},{:.1} {} {:.1},{:.1}\" fill=\"#e8c877\" opacity=\"0.16\"/>\n",
        px(0), y1, pontos.join(" "), px(cues.len() - 1), y1
    ));
    s.push_str(&format!("<polyline points=\"{}\" fill=\"none\" stroke=\"#e8c877\" stroke-width=\"3\" stroke-linejoin=\"round\"/>\n", pontos.join(" ")));
    let mut acumulado = 0.0;
    for (i, c) in cues.iter().enumerate() {
        s.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"7\" fill=\"#f3e5c3\" stroke=\"#7a1626\" stroke-width=\"3\"/>\n",
            px(i), py(c.tensao)
        ));
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"Georgia,serif\" font-size=\"14\" fill=\"#f3e5c3\" text-anchor=\"middle\">{}</text>\n",
            px(i), py(c.tensao) - 14.0, fmt2(c.tensao)
        ));
        // Rótulo do cue: número, clima, andamento e início.
        let rotulo = format!("{:02} {}", i + 1, c.clima.nome);
        let detalhe = format!("{} bpm · {}", c.bpm, tempo_texto(acumulado));
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"378\" font-family=\"Georgia,serif\" font-size=\"14\" fill=\"#f3e5c3\" text-anchor=\"middle\">{}</text>\n<text x=\"{:.1}\" y=\"398\" font-family=\"Georgia,serif\" font-size=\"12\" fill=\"#b9a8d9\" text-anchor=\"middle\">{}</text>\n",
            px(i), escapar(&rotulo), px(i), escapar(&detalhe)
        ));
        acumulado += c.duracao_segundos();
    }
    s.push_str(&format!(
        "<text x=\"70\" y=\"438\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"#b9a8d9\">ARA 823 · Trilha Sonora — tensão por cena (clima + intensidade), trilha de {} no total. Gerado pelo próprio código.</text>\n",
        tempo_texto(acumulado)
    ));
    s.push_str("</svg>\n");
    s
}
