//! Filme de demonstração fixo: “O Farol de Vidro”, oito cenas com
//! clima e intensidade declarados. A demo é determinística e offline:
//! mesmos cues, mesmos bytes de MIDI/WAV, em qualquer máquina.

use crate::nucleo::*;

pub const TITULO_FILME: &str = "O Farol de Vidro";

/// (cena, clima, intensidade dramática 0–1, compassos)
pub const CENAS: &[(&str, &str, f64, u32)] = &[
    ("Abertura: o barco chega", "aventura", 0.55, 4),
    ("Marina encontra o faroleiro", "ternura", 0.35, 4),
    ("Uma chave sem fechadura", "misterio", 0.60, 4),
    ("Perseguição no quebra-mar", "tensao", 0.90, 4),
    ("A carta que não chegou", "tristeza", 0.50, 4),
    ("O porão do farol", "terror", 0.95, 4),
    ("A luz volta a girar", "triunfo", 0.80, 4),
    ("Créditos sobre o mar calmo", "ternura", 0.20, 4),
];

pub fn cues_demo() -> Vec<Cue> {
    CENAS.iter().enumerate().map(|(i, (cena, clima, intensidade, compassos))| {
        gerar_cue(cena, clima, 823 + i as u64, *compassos, *intensidade)
            .expect("cenas da demo são válidas")
    }).collect()
}

pub fn relatorio_demo() -> String {
    let cues = cues_demo();
    let mut s = String::new();
    s.push_str("ARA 823 · Trilha Sonora — demonstração\n");
    s.push_str(&format!("Filme fictício: {} ({} cenas, sementes 823–830)\n\n", TITULO_FILME, cues.len()));
    s.push_str("Folha de cues:\n");
    let mut acumulado = 0.0;
    for (i, c) in cues.iter().enumerate() {
        s.push_str(&format!(
            "  {:02} {} — {} ({}), {} bpm, tônica {}, {} notas ({} de melodia), {} (início {}), tensão {}\n",
            i + 1, c.cena, c.clima.nome, c.clima.modo, c.bpm, nome_nota(c.tonica),
            c.notas.len(), c.notas_da_voz(0), tempo_texto(c.duracao_segundos()),
            tempo_texto(acumulado), fmt2(c.tensao)
        ));
        acumulado += c.duracao_segundos();
    }
    s.push_str(&format!("Duração total da trilha: {} ({} s)\n\n", tempo_texto(acumulado), fmt1(acumulado)));

    s.push_str("Curva de tensão:\n");
    for (cena, tensao) in curva_tensao(&cues) {
        let barras = (tensao * 30.0).round() as usize;
        s.push_str(&format!("  {:<34} {} {}\n", cena, "█".repeat(barras), fmt2(tensao)));
    }

    let motivo = leitmotif("Marina");
    s.push_str(&format!(
        "\nLeitmotif de Marina: {} (durações {} tempos)\n",
        notas_texto(&motivo.notas),
        motivo.duracoes.iter().map(|d| fmt1(*d)).collect::<Vec<_>>().join(", ")
    ));
    s.push_str(&format!("  inversão:    {}\n", notas_texto(&inversao(&motivo))));
    s.push_str(&format!(
        "  aumentação:  {} (durações {} tempos)\n",
        notas_texto(&motivo.notas),
        aumentacao(&motivo).iter().map(|d| fmt1(*d)).collect::<Vec<_>>().join(", ")
    ));
    s.push_str(&format!("  retrógrado:  {}\n", notas_texto(&retrogrado(&motivo))));

    let climax = &cues[5];
    let midi = midi_bytes(climax);
    let wav = wav_bytes(climax);
    s.push_str(&format!(
        "\nExportação do cue 06 ({}): MIDI SMF {} bytes (fnv1a {}), WAV {} bytes, {} Hz mono 16 bits (fnv1a {})\n",
        climax.cena, midi.len(), fnv1a(&midi), wav.len(), TAXA_WAV, fnv1a(&wav)
    ));
    s.push_str("Tudo local e determinístico: sem nuvem, sem amostras, sem rede.\n");
    s
}
