//! Testes do ARA 823: núcleo (climas, cue, leitmotif, MIDI, WAV,
//! folha de cues), demo determinística, gráfico e servidor local.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use ara823::exemplo::{cues_demo, relatorio_demo};
use ara823::grafico::grafico_svg;
use ara823::json::{cue_json, demo_json, escapar};
use ara823::nucleo::*;
use ara823::web::servir_listener;

#[test]
fn mapa_de_climas_completo() {
    assert_eq!(CLIMAS.len(), 8);
    for id in ["aventura", "ternura", "misterio", "tensao", "tristeza", "triunfo", "comedia", "terror"] {
        let c = clima_por_id(id).unwrap_or_else(|| panic!("clima {} existe", id));
        assert_eq!(c.escala.len(), 7);
        assert!(c.bpm_min < c.bpm_max);
        assert!((0.0..=1.0).contains(&c.tensao_base));
    }
    assert!(clima_por_id("inexistente").is_none());
    // Terror é o clima mais tenso; ternura, o mais calmo.
    assert!(clima_por_id("terror").unwrap().tensao_base > clima_por_id("tensao").unwrap().tensao_base);
    assert!(clima_por_id("ternura").unwrap().tensao_base < clima_por_id("tristeza").unwrap().tensao_base);
}

#[test]
fn cue_deterministico_e_na_escala() {
    let a = gerar_cue("Cena", "misterio", 42, 4, 0.6).unwrap();
    let b = gerar_cue("Cena", "misterio", 42, 4, 0.6).unwrap();
    assert_eq!(a.bpm, b.bpm);
    assert_eq!(a.notas, b.notas);
    assert!((72..=92).contains(&a.bpm));
    // Toda nota pertence à escala dórica a partir da tônica.
    for n in &a.notas {
        let classe = (n.midi as i32 - a.tonica as i32).rem_euclid(12);
        assert!(a.clima.escala.contains(&classe), "nota {} fora da escala", n.midi);
    }
    // Três vozes presentes e melodia resolve na oitava da tônica.
    assert!(a.notas_da_voz(0) > 0 && a.notas_da_voz(1) == 8 && a.notas_da_voz(2) == 12);
    let ultima = a.notas.iter().filter(|n| n.voz == 0).last().unwrap();
    assert_eq!(ultima.midi, a.tonica + 12);
    assert!(gerar_cue("X", "nada", 1, 4, 0.5).is_err());
    assert!(gerar_cue("X", "terror", 1, 0, 0.5).is_err());
    assert!(gerar_cue("X", "terror", 1, 99, 0.5).is_err());
}

#[test]
fn sementes_diferentes_geram_cues_diferentes() {
    let a = gerar_cue("Cena", "aventura", 1, 4, 0.5).unwrap();
    let b = gerar_cue("Cena", "aventura", 2, 4, 0.5).unwrap();
    assert_ne!(a.notas, b.notas);
}

#[test]
fn leitmotif_e_variacoes() {
    let m = leitmotif("Marina");
    assert_eq!(m.notas.len(), 5);
    assert_eq!(leitmotif("Marina"), m, "mesmo nome, mesmo tema");
    assert_ne!(leitmotif("Faroleiro").notas, m.notas);
    let inv = inversao(&m);
    assert_eq!(inv[0], m.notas[0], "inversão fixa a primeira nota");
    for (original, invertida) in m.notas.iter().zip(&inv) {
        assert_eq!(*original as i32 - m.notas[0] as i32, m.notas[0] as i32 - *invertida as i32);
    }
    assert_eq!(aumentacao(&m), m.duracoes.iter().map(|d| d * 2.0).collect::<Vec<_>>());
    let retro = retrogrado(&m);
    assert_eq!(retro.first(), m.notas.last());
    assert_eq!(retro.last(), m.notas.first());
}

#[test]
fn midi_smf_valido() {
    let cue = gerar_cue("O porão do farol", "terror", 828, 4, 0.95).unwrap();
    let midi = midi_bytes(&cue);
    assert_eq!(&midi[0..4], b"MThd");
    assert_eq!(u32::from_be_bytes(midi[4..8].try_into().unwrap()), 6);
    assert_eq!(u16::from_be_bytes(midi[8..10].try_into().unwrap()), 0, "formato 0");
    assert_eq!(u16::from_be_bytes(midi[10..12].try_into().unwrap()), 1, "uma trilha");
    assert_eq!(u16::from_be_bytes(midi[12..14].try_into().unwrap()), 480, "480 ppq");
    assert_eq!(&midi[14..18], b"MTrk");
    let tamanho_trilha = u32::from_be_bytes(midi[18..22].try_into().unwrap()) as usize;
    assert_eq!(22 + tamanho_trilha, midi.len(), "tamanho da trilha confere");
    assert_eq!(&midi[midi.len() - 3..], &[0xFF, 0x2F, 0x00], "fim de trilha");
    // Meta de andamento presente e determinístico.
    assert!(midi.windows(3).any(|w| w == [0xFF, 0x51, 0x03]));
    assert_eq!(midi_bytes(&cue), midi);
    // Note on/off em pares.
    let ons = midi.iter().filter(|&&b| (0x90..=0x92).contains(&b)).count();
    assert!(ons >= cue.notas.len());
}

#[test]
fn wav_pcm_valido() {
    let cue = gerar_cue("Abertura", "aventura", 823, 4, 0.55).unwrap();
    let wav = wav_bytes(&cue);
    assert_eq!(&wav[0..4], b"RIFF");
    assert_eq!(&wav[8..12], b"WAVE");
    assert_eq!(u16::from_le_bytes(wav[20..22].try_into().unwrap()), 1, "PCM");
    assert_eq!(u16::from_le_bytes(wav[22..24].try_into().unwrap()), 1, "mono");
    assert_eq!(u32::from_le_bytes(wav[24..28].try_into().unwrap()), TAXA_WAV);
    assert_eq!(u16::from_le_bytes(wav[34..36].try_into().unwrap()), 16, "16 bits");
    let dados = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
    assert_eq!(44 + dados, wav.len());
    let segundos = dados as f64 / 2.0 / TAXA_WAV as f64;
    assert!((segundos - cue.duracao_segundos()).abs() < 0.3, "duração do WAV acompanha o cue");
    // Não é silêncio.
    assert!(wav[44..].iter().any(|&b| b != 0));
    assert_eq!(wav_bytes(&cue), wav, "WAV determinístico");
}

#[test]
fn folha_de_cues_e_curva() {
    let cues = cues_demo();
    assert_eq!(cues.len(), 8);
    let folha = folha_de_cues("O Farol de Vidro", &cues);
    assert!(folha.contains("# Folha de cues — O Farol de Vidro"));
    assert!(folha.contains("O porão do farol"));
    assert!(folha.contains("Duração total da trilha:"));
    let curva = curva_tensao(&cues);
    // O clímax de terror é o ponto mais alto; os créditos, o mais baixo.
    let maximo = curva.iter().enumerate().max_by(|a, b| a.1.1.partial_cmp(&b.1.1).unwrap()).unwrap();
    assert_eq!(maximo.0, 5);
    let minimo = curva.iter().enumerate().min_by(|a, b| a.1.1.partial_cmp(&b.1.1).unwrap()).unwrap();
    assert_eq!(minimo.0, 7);
}

#[test]
fn demo_deterministica_com_valores() {
    let a = relatorio_demo();
    assert_eq!(a, relatorio_demo());
    assert!(a.contains("O Farol de Vidro"));
    assert!(a.contains("Leitmotif de Marina:"));
    assert!(a.contains("MIDI SMF"));
    assert!(a.contains("WAV"));
    assert!(a.contains("Curva de tensão:"));
}

#[test]
fn grafico_svg_deterministico() {
    let svg = grafico_svg();
    assert_eq!(svg, grafico_svg());
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("Curva de tensão"));
    assert!(svg.contains("polyline"));
    for clima in ["Aventura", "Terror", "Triunfo"] {
        assert!(svg.contains(clima), "gráfico cita {}", clima);
    }
}

#[test]
fn json_escapa_e_cue_tem_notas() {
    assert_eq!(escapar("a\"b\\c\n"), "a\\\"b\\\\c\\n");
    let cue = gerar_cue("Cena \"x\"", "comedia", 7, 2, 0.4).unwrap();
    let json = cue_json(&cue);
    assert!(json.contains("\\\"x\\\""));
    assert!(json.contains("\"notas\":["));
    assert!(demo_json().contains("\"cues\":["));
}

fn pedir(porta: u16, caminho: &str) -> String {
    let mut fluxo = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    fluxo.write_all(format!("GET {} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n", caminho).as_bytes()).unwrap();
    let mut resposta = String::new();
    fluxo.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_responde_health_e_dominio() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || { let _ = servir_listener(listener); });

    let saude = pedir(porta, "/api/health");
    assert!(saude.contains("200 OK"), "health: {}", &saude[..80.min(saude.len())]);
    assert!(saude.contains("\"status\":\"ok\""));
    assert!(saude.contains("8230"));

    let pagina = pedir(porta, "/");
    assert!(pagina.contains("FOSSO DA ORQUESTRA"));
    assert!(pagina.contains("AudioContext"), "página toca com WebAudio");
    assert!(!pagina.contains("http://cdn") && !pagina.contains("https://cdn"), "sem CDN");

    let cue = pedir(porta, "/api/cue?clima=terror&seed=828&cena=O%20por%C3%A3o");
    assert!(cue.contains("\"clima\":\"terror\""));
    assert!(cue.contains("\"notas\":["));

    let motivo = pedir(porta, "/api/leitmotif?personagem=Marina");
    assert!(motivo.contains("\"inversao\":["));

    let demo = pedir(porta, "/api/demo");
    assert!(demo.contains("O Farol de Vidro"));

    let nao_existe = pedir(porta, "/api/nada");
    assert!(nao_existe.contains("404"));

    let clima_ruim = pedir(porta, "/api/cue?clima=nada");
    assert!(clima_ruim.contains("400"));
}
