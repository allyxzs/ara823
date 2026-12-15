//! CLI do ARA 823 · Trilha Sonora: demo, climas, cues, gerar, grafico, serve.

use std::process::ExitCode;

use ara823::exemplo::{cues_demo, relatorio_demo, TITULO_FILME};
use ara823::grafico::grafico_svg;
use ara823::nucleo::*;
use ara823::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 823 · Trilha Sonora — música sob medida para cenas e jogos
Cues determinísticos por clima, leitmotif, curva de tensão, MIDI e WAV locais.

Uso:
  ara823 demo                  filme de demonstração fixo (O Farol de Vidro)
  ara823 climas                mapa de climas: modo, andamento, instrumentação
  ara823 cues                  folha de cues (cue sheet) da demonstração
  ara823 gerar [opções]        gera o cue de uma cena (e exporta MIDI/WAV)
  ara823 leitmotif [nome]      tema do personagem e suas variações
  ara823 grafico [caminho]     curva de tensão em SVG (padrão: assets/grafico.svg)
  ara823 serve [porta]         fosso de orquestra em http://127.0.0.1:8230/
  ara823 --version             mostra a versão
  ara823 --help                esta ajuda

Opções de gerar:
  --clima ID        aventura|ternura|misterio|tensao|tristeza|triunfo|comedia|terror
  --cena \"...\"      título da cena
  --seed N          semente (mesma semente, mesmo cue)
  --compassos N     1 a 32 (padrão 4)
  --intensidade N   intensidade dramática 0–1 (padrão 0,6)
  --midi caminho    grava o MIDI SMF do cue
  --wav caminho     grava o WAV sintetizado do cue

Exemplos:
  ara823 gerar --clima terror --cena \"O porão do farol\" --seed 828 --midi cue.mid --wav cue.wav
  ara823 leitmotif Marina

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match comando {
        "demo" => { print!("{}", relatorio_demo()); ExitCode::SUCCESS }
        "climas" => {
            println!("Mapa de climas ({}):", CLIMAS.len());
            for c in CLIMAS {
                println!("  {:<10} {} — modo {}, {}–{} bpm, tensão típica {}", c.id, c.nome, c.modo, c.bpm_min, c.bpm_max, fmt2(c.tensao_base));
                println!("             instrumentação: {}", c.instrumentacao);
                println!("             {}", c.descricao);
            }
            ExitCode::SUCCESS
        }
        "cues" => { print!("{}", folha_de_cues(TITULO_FILME, &cues_demo())); ExitCode::SUCCESS }
        "leitmotif" => {
            let nome = args.get(1).cloned().unwrap_or_else(|| "Marina".to_string());
            let m = leitmotif(&nome);
            println!("Leitmotif de {}: {}", m.personagem, notas_texto(&m.notas));
            println!("  durações:    {} tempos", m.duracoes.iter().map(|d| fmt1(*d)).collect::<Vec<_>>().join(", "));
            println!("  inversão:    {}", notas_texto(&inversao(&m)));
            println!("  aumentação:  {} tempos", aumentacao(&m).iter().map(|d| fmt1(*d)).collect::<Vec<_>>().join(", "));
            println!("  retrógrado:  {}", notas_texto(&retrogrado(&m)));
            ExitCode::SUCCESS
        }
        "gerar" => gerar_cli(&args[1..]),
        "grafico" => {
            let caminho = args.get(1).cloned().unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => { println!("gráfico gravado em {}", caminho); ExitCode::SUCCESS }
                Err(e) => { eprintln!("não consegui gravar {}: {}", caminho, e); ExitCode::from(2) }
            }
        }
        "serve" => {
            let porta = match args.get(1) {
                None => PORTA_PADRAO,
                Some(p) => match p.parse::<u16>() {
                    Ok(p) => p,
                    Err(_) => { eprintln!("porta inválida: {} (padrão {})", p, PORTA_PADRAO); return ExitCode::from(2); }
                },
            };
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => { eprintln!("não consegui abrir o fosso em 127.0.0.1:{}: {}", porta, e); ExitCode::from(2) }
            }
        }
        "--version" | "-v" | "versao" => { println!("ARA 823 · Trilha Sonora 1.0.0"); ExitCode::SUCCESS }
        "--help" | "-h" | "help" | "ajuda" => { println!("{}", AJUDA); ExitCode::SUCCESS }
        outro => { eprintln!("comando desconhecido: {}\n\n{}", outro, AJUDA); ExitCode::from(2) }
    }
}

fn gerar_cli(args: &[String]) -> ExitCode {
    let mut clima = "misterio".to_string();
    let mut cena = "Cena sem título".to_string();
    let mut seed: u64 = 823;
    let mut compassos: u32 = 4;
    let mut intensidade: f64 = 0.6;
    let mut midi: Option<String> = None;
    let mut wav: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        let valor = args.get(i + 1).cloned();
        let Some(valor) = valor else {
            eprintln!("{} pede um valor\n\n{}", flag, AJUDA);
            return ExitCode::from(2);
        };
        match flag {
            "--clima" => clima = valor,
            "--cena" => cena = valor,
            "--seed" => match valor.parse() { Ok(v) => seed = v, Err(_) => { eprintln!("--seed pede um número inteiro"); return ExitCode::from(2); } },
            "--compassos" => match valor.parse() { Ok(v) => compassos = v, Err(_) => { eprintln!("--compassos pede um número inteiro"); return ExitCode::from(2); } },
            "--intensidade" => match valor.replace(',', ".").parse() { Ok(v) => intensidade = v, Err(_) => { eprintln!("--intensidade pede um número entre 0 e 1"); return ExitCode::from(2); } },
            "--midi" => midi = Some(valor),
            "--wav" => wav = Some(valor),
            outro => { eprintln!("opção desconhecida: {}\n\n{}", outro, AJUDA); return ExitCode::from(2); }
        }
        i += 2;
    }
    let cue = match gerar_cue(&cena, &clima, seed, compassos, intensidade) {
        Ok(c) => c,
        Err(e) => { eprintln!("cue recusado: {}", e); return ExitCode::from(2); }
    };
    println!("Cue: {} — {} (modo {}), {} bpm, tônica {}, {} compassos, {} ({} s), tensão {}",
        cue.cena, cue.clima.nome, cue.clima.modo, cue.bpm, nome_nota(cue.tonica),
        cue.compassos, tempo_texto(cue.duracao_segundos()), fmt1(cue.duracao_segundos()), fmt2(cue.tensao));
    println!("Instrumentação sugerida: {} (programa MIDI {} na melodia)", cue.clima.instrumentacao, cue.clima.programa_midi);
    println!("Notas: {} ({} melodia, {} baixo, {} colchão)",
        cue.notas.len(), cue.notas_da_voz(0), cue.notas_da_voz(1), cue.notas_da_voz(2));
    let melodia: Vec<u8> = cue.notas.iter().filter(|n| n.voz == 0).map(|n| n.midi).collect();
    println!("Melodia: {}", notas_texto(&melodia));
    if let Some(caminho) = midi {
        let bytes = midi_bytes(&cue);
        match std::fs::write(&caminho, &bytes) {
            Ok(()) => println!("MIDI gravado em {} ({} bytes, fnv1a {})", caminho, bytes.len(), fnv1a(&bytes)),
            Err(e) => { eprintln!("não consegui gravar {}: {}", caminho, e); return ExitCode::from(2); }
        }
    }
    if let Some(caminho) = wav {
        let bytes = wav_bytes(&cue);
        match std::fs::write(&caminho, &bytes) {
            Ok(()) => println!("WAV gravado em {} ({} bytes, {} Hz mono 16 bits, fnv1a {})", caminho, bytes.len(), TAXA_WAV, fnv1a(&bytes)),
            Err(e) => { eprintln!("não consegui gravar {}: {}", caminho, e); return ExitCode::from(2); }
        }
    }
    ExitCode::SUCCESS
}
