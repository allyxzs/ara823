//! JSON mínimo escrito à mão (só stdlib): escape de texto e as
//! respostas da API local.

use crate::exemplo::{cues_demo, TITULO_FILME};
use crate::nucleo::*;

pub fn escapar(texto: &str) -> String {
    let mut s = String::with_capacity(texto.len() + 2);
    for c in texto.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            c if (c as u32) < 0x20 => s.push_str(&format!("\\u{:04x}", c as u32)),
            c => s.push(c),
        }
    }
    s
}

pub fn texto_json(texto: &str) -> String {
    format!("\"{}\"", escapar(texto))
}

fn numero(v: f64) -> String {
    if v == v.trunc() && v.abs() < 1e15 {
        format!("{:.1}", v)
    } else {
        format!("{:.4}", v).trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

pub fn cue_json(c: &Cue) -> String {
    let notas: Vec<String> = c.notas.iter().map(|n| format!(
        "{{\"midi\":{},\"nome\":{},\"inicio\":{},\"duracao\":{},\"velocidade\":{},\"voz\":{}}}",
        n.midi, texto_json(&nome_nota(n.midi)), numero(n.inicio), numero(n.duracao), n.velocidade, n.voz
    )).collect();
    format!(
        "{{\"cena\":{},\"clima\":{},\"clima_nome\":{},\"modo\":{},\"bpm\":{},\"tonica\":{},\"tonica_nome\":{},\"compassos\":{},\"duracao_segundos\":{},\"tensao\":{},\"instrumentacao\":{},\"notas\":[{}]}}",
        texto_json(&c.cena), texto_json(c.clima.id), texto_json(c.clima.nome),
        texto_json(c.clima.modo), c.bpm, c.tonica, texto_json(&nome_nota(c.tonica)),
        c.compassos, numero(c.duracao_segundos()), numero(c.tensao),
        texto_json(c.clima.instrumentacao), notas.join(",")
    )
}

pub fn demo_json() -> String {
    let cues = cues_demo();
    let itens: Vec<String> = cues.iter().map(cue_json).collect();
    let total: f64 = cues.iter().map(|c| c.duracao_segundos()).sum();
    format!(
        "{{\"filme\":{},\"duracao_total_segundos\":{},\"cues\":[{}]}}",
        texto_json(TITULO_FILME), numero(total), itens.join(",")
    )
}

pub fn climas_json() -> String {
    let itens: Vec<String> = CLIMAS.iter().map(|c| format!(
        "{{\"id\":{},\"nome\":{},\"modo\":{},\"bpm_min\":{},\"bpm_max\":{},\"instrumentacao\":{},\"tensao_base\":{},\"descricao\":{}}}",
        texto_json(c.id), texto_json(c.nome), texto_json(c.modo), c.bpm_min, c.bpm_max,
        texto_json(c.instrumentacao), numero(c.tensao_base), texto_json(c.descricao)
    )).collect();
    format!("{{\"climas\":[{}]}}", itens.join(","))
}

pub fn motivo_json(personagem: &str) -> String {
    let m = leitmotif(personagem);
    let lista = |notas: &[u8]| notas.iter().map(|&n| format!("{{\"midi\":{},\"nome\":{}}}", n, texto_json(&nome_nota(n)))).collect::<Vec<_>>().join(",");
    format!(
        "{{\"personagem\":{},\"notas\":[{}],\"duracoes\":[{}],\"inversao\":[{}],\"aumentacao\":[{}],\"retrogrado\":[{}]}}",
        texto_json(&m.personagem), lista(&m.notas),
        m.duracoes.iter().map(|d| numero(*d)).collect::<Vec<_>>().join(","),
        lista(&inversao(&m)),
        aumentacao(&m).iter().map(|d| numero(*d)).collect::<Vec<_>>().join(","),
        lista(&retrogrado(&m))
    )
}
