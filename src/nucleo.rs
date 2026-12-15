//! Núcleo do ARA 823 · Trilha Sonora: mapa de climas (modo/escala,
//! andamento, instrumentação), geração determinística de cues, leitmotif
//! com variações, curva de tensão, folha de cues e exportação MIDI SMF
//! e WAV sintetizado — tudo com a stdlib, sem crates e sem rede.

/// Um clima de cena e a receita musical que o acompanha.
#[derive(Debug, Clone, Copy)]
pub struct Clima {
    pub id: &'static str,
    pub nome: &'static str,
    pub modo: &'static str,
    /// Intervalos da escala em semitons a partir da tônica.
    pub escala: &'static [i32],
    pub bpm_min: u32,
    pub bpm_max: u32,
    pub instrumentacao: &'static str,
    /// Programa General MIDI sugerido para a melodia.
    pub programa_midi: u8,
    /// Tensão típica do clima, de 0,0 (calma) a 1,0 (pânico).
    pub tensao_base: f64,
    pub descricao: &'static str,
}

pub const CLIMAS: &[Clima] = &[
    Clima { id: "aventura", nome: "Aventura", modo: "jônio (maior)", escala: &[0, 2, 4, 5, 7, 9, 11], bpm_min: 112, bpm_max: 132, instrumentacao: "trompas, cordas em ostinato, tímpanos", programa_midi: 60, tensao_base: 0.45, descricao: "tema largo que anda para a frente; bom para abertura e viagem" },
    Clima { id: "ternura", nome: "Ternura", modo: "lídio", escala: &[0, 2, 4, 6, 7, 9, 11], bpm_min: 60, bpm_max: 76, instrumentacao: "piano solo, violoncelo, harpa em arpejos", programa_midi: 0, tensao_base: 0.15, descricao: "quarta aumentada que flutua; encontro, lembrança, créditos" },
    Clima { id: "misterio", nome: "Mistério", modo: "dórico", escala: &[0, 2, 3, 5, 7, 9, 10], bpm_min: 72, bpm_max: 92, instrumentacao: "clarinete baixo, vibrafone, cordas em pizzicato", programa_midi: 71, tensao_base: 0.55, descricao: "menor com sexta maior: pergunta sem resposta" },
    Clima { id: "tensao", nome: "Tensão", modo: "frígio", escala: &[0, 1, 3, 5, 7, 8, 10], bpm_min: 120, bpm_max: 148, instrumentacao: "cordas em tremolo, piano preparado, percussão seca", programa_midi: 48, tensao_base: 0.85, descricao: "segunda menor colada na tônica; perseguição e relógio correndo" },
    Clima { id: "tristeza", nome: "Tristeza", modo: "eólio (menor natural)", escala: &[0, 2, 3, 5, 7, 8, 10], bpm_min: 52, bpm_max: 68, instrumentacao: "violoncelo solo, piano espaçado, coro sem palavras", programa_midi: 42, tensao_base: 0.30, descricao: "descida lenta; perda, despedida, chuva na janela" },
    Clima { id: "triunfo", nome: "Triunfo", modo: "mixolídio", escala: &[0, 2, 4, 5, 7, 9, 10], bpm_min: 100, bpm_max: 120, instrumentacao: "metais em bloco, coro, caixa e pratos", programa_midi: 61, tensao_base: 0.35, descricao: "maior com sétima menor: vitória com poeira na bota" },
    Clima { id: "comedia", nome: "Comédia", modo: "jônio com cromatismo", escala: &[0, 2, 4, 5, 7, 9, 11], bpm_min: 126, bpm_max: 150, instrumentacao: "fagote, xilofone, cordas em pizzicato rápido", programa_midi: 13, tensao_base: 0.25, descricao: "saltos curtos e pausas no lugar errado de propósito" },
    Clima { id: "terror", nome: "Terror", modo: "lócrio", escala: &[0, 1, 3, 5, 6, 8, 10], bpm_min: 44, bpm_max: 60, instrumentacao: "cordas em glissando, piano grave, silêncio calculado", programa_midi: 48, tensao_base: 0.95, descricao: "quinta diminuta: o chão some debaixo do tema" },
];

pub fn clima_por_id(id: &str) -> Option<&'static Clima> {
    let alvo = id.trim().to_lowercase();
    CLIMAS.iter().find(|c| c.id == alvo)
}

/// Nota de um cue. Tempos em tempos (batidas) de semínima.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Nota {
    pub midi: u8,
    pub inicio: f64,
    pub duracao: f64,
    pub velocidade: u8,
    /// 0 = melodia, 1 = baixo, 2 = acorde (colchão).
    pub voz: u8,
}

/// Um cue: a música de uma cena.
#[derive(Debug, Clone)]
pub struct Cue {
    pub id: String,
    pub cena: String,
    pub clima: &'static Clima,
    pub tonica: u8,
    pub bpm: u32,
    pub compassos: u32,
    pub notas: Vec<Nota>,
    pub tensao: f64,
}

impl Cue {
    pub fn duracao_segundos(&self) -> f64 {
        self.compassos as f64 * 4.0 * 60.0 / self.bpm as f64
    }
    pub fn notas_da_voz(&self, voz: u8) -> usize {
        self.notas.iter().filter(|n| n.voz == voz).count()
    }
}

/// Gerador pseudoaleatório determinístico (xorshift64*): mesma semente,
/// mesmo cue, em qualquer máquina.
pub struct Semente(u64);

impl Semente {
    pub fn nova(s: u64) -> Self {
        Semente(if s == 0 { 0x9E37_79B9_7F4A_7C15 } else { s ^ 0xA823_5EED_0000_0001 })
    }
    pub fn proximo(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn faixa(&mut self, n: u64) -> u64 {
        if n == 0 { 0 } else { self.proximo() % n }
    }
}

/// Tensão de uma cena: mistura a tensão típica do clima com a
/// intensidade dramática declarada (0–1) da cena.
pub fn tensao_cena(clima: &Clima, intensidade: f64) -> f64 {
    (clima.tensao_base * 0.6 + intensidade.clamp(0.0, 1.0) * 0.4).clamp(0.0, 1.0)
}

fn grau_para_midi(tonica: u8, escala: &[i32], grau: i32) -> u8 {
    let n = escala.len() as i32;
    let oitava = grau.div_euclid(n);
    let idx = grau.rem_euclid(n) as usize;
    (tonica as i32 + escala[idx] + 12 * oitava).clamp(0, 127) as u8
}

/// Gera o cue de uma cena: melodia que passeia pela escala do clima
/// (passos curtos, saltos raros, respiro no fim da frase), baixo na
/// tônica/dominante e colchão com a tríade do compasso.
pub fn gerar_cue(cena: &str, clima_id: &str, semente: u64, compassos: u32, intensidade: f64) -> Result<Cue, String> {
    let clima = clima_por_id(clima_id)
        .ok_or_else(|| format!("clima desconhecido: {} (veja: ara823 climas)", clima_id))?;
    if !(1..=32).contains(&compassos) {
        return Err("compassos deve ficar entre 1 e 32".to_string());
    }
    let mut rng = Semente::nova(semente);
    let bpm = clima.bpm_min + rng.faixa((clima.bpm_max - clima.bpm_min + 1) as u64) as u32;
    // Tônica entre Dó3 (48) e Sol3 (55), sorteada pela semente.
    let tonica = 48 + rng.faixa(8) as u8;
    let mut notas: Vec<Nota> = Vec::new();
    let mut grau: i32 = 7; // começa uma oitava acima da tônica
    for compasso in 0..compassos {
        let base = compasso as f64 * 4.0;
        // Colchão: tríade do grau I (ou IV/V alternando) o compasso todo.
        let raiz = [0i32, 3, 4, 0][(compasso % 4) as usize];
        for passo in [0i32, 2, 4] {
            notas.push(Nota { midi: grau_para_midi(tonica, clima.escala, raiz + passo), inicio: base, duracao: 4.0, velocidade: 46, voz: 2 });
        }
        // Baixo: tônica no 1, dominante no 3.
        notas.push(Nota { midi: grau_para_midi(tonica - 12, clima.escala, 0), inicio: base, duracao: 1.8, velocidade: 78, voz: 1 });
        notas.push(Nota { midi: grau_para_midi(tonica - 12, clima.escala, 4), inicio: base + 2.0, duracao: 1.8, velocidade: 70, voz: 1 });
        // Melodia: colcheias com respiros; último compasso resolve na tônica.
        for colcheia in 0..8u32 {
            let ultimo = compasso == compassos - 1 && colcheia >= 6;
            if ultimo {
                if colcheia == 6 {
                    notas.push(Nota { midi: grau_para_midi(tonica, clima.escala, 7), inicio: base + 3.0, duracao: 1.0, velocidade: 92, voz: 0 });
                }
                continue;
            }
            if rng.faixa(10) < 2 {
                continue; // respiro
            }
            let salto = match rng.faixa(10) {
                0..=5 => rng.faixa(3) as i32 - 1,      // passo curto
                6..=8 => (rng.faixa(3) as i32 - 1) * 2, // terça
                _ => if rng.faixa(2) == 0 { 4 } else { -4 }, // salto de quinta
            };
            grau = (grau + salto).clamp(3, 13);
            let dur = if rng.faixa(4) == 0 { 1.0 } else { 0.5 };
            notas.push(Nota {
                midi: grau_para_midi(tonica, clima.escala, grau),
                inicio: base + colcheia as f64 * 0.5,
                duracao: dur,
                velocidade: 80 + rng.faixa(25) as u8,
                voz: 0,
            });
        }
    }
    notas.sort_by(|a, b| a.inicio.partial_cmp(&b.inicio).unwrap().then(a.voz.cmp(&b.voz)).then(a.midi.cmp(&b.midi)));
    Ok(Cue {
        id: format!("CUE-{:02}", semente % 100),
        cena: cena.to_string(),
        clima,
        tonica,
        bpm,
        compassos,
        notas,
        tensao: tensao_cena(clima, intensidade),
    })
}

const NOMES: [&str; 12] = ["Dó", "Dó#", "Ré", "Ré#", "Mi", "Fá", "Fá#", "Sol", "Sol#", "Lá", "Lá#", "Si"];

pub fn nome_nota(midi: u8) -> String {
    format!("{}{}", NOMES[(midi % 12) as usize], midi as i32 / 12 - 1)
}

/// Leitmotif de um personagem: cinco notas derivadas do nome (hash
/// estável), em modo dórico sobre Ré — o mesmo nome, o mesmo tema.
#[derive(Debug, Clone, PartialEq)]
pub struct Motivo {
    pub personagem: String,
    pub notas: Vec<u8>,
    pub duracoes: Vec<f64>,
}

pub fn leitmotif(personagem: &str) -> Motivo {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in personagem.trim().to_lowercase().bytes() {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let mut rng = Semente::nova(hash);
    let dorico = clima_por_id("misterio").unwrap().escala;
    let mut grau: i32 = 7;
    let mut notas = Vec::new();
    let mut duracoes = Vec::new();
    for i in 0..5 {
        if i > 0 {
            grau = (grau + rng.faixa(5) as i32 - 2).clamp(4, 12);
        }
        notas.push(grau_para_midi(50, dorico, grau)); // Ré3
        duracoes.push([1.0, 0.5, 0.5, 1.0, 2.0][i]);
    }
    Motivo { personagem: personagem.trim().to_string(), notas, duracoes }
}

/// Inversão: espelha os intervalos em torno da primeira nota.
pub fn inversao(m: &Motivo) -> Vec<u8> {
    let eixo = m.notas.first().copied().unwrap_or(60) as i32;
    m.notas.iter().map(|&n| (2 * eixo - n as i32).clamp(0, 127) as u8).collect()
}

/// Aumentação: mesmas notas, durações dobradas (o tema “cresce”).
pub fn aumentacao(m: &Motivo) -> Vec<f64> {
    m.duracoes.iter().map(|d| d * 2.0).collect()
}

/// Retrógrado: o tema de trás para a frente.
pub fn retrogrado(m: &Motivo) -> Vec<u8> {
    m.notas.iter().rev().copied().collect()
}

pub fn notas_texto(notas: &[u8]) -> String {
    notas.iter().map(|&n| nome_nota(n)).collect::<Vec<_>>().join(" · ")
}

/// Folha de cues (cue sheet) em Markdown, com timecode acumulado —
/// o documento que o compositor entrega para a mixagem.
pub fn folha_de_cues(titulo: &str, cues: &[Cue]) -> String {
    let mut s = format!("# Folha de cues — {}\n\n", titulo);
    s.push_str("| Cue | Cena | Clima (modo) | Andamento | Duração | Início | Tensão | Instrumentação |\n");
    s.push_str("|---|---|---|---|---|---|---|---|\n");
    let mut acumulado = 0.0f64;
    for (i, c) in cues.iter().enumerate() {
        let dur = c.duracao_segundos();
        s.push_str(&format!(
            "| {} | {} | {} ({}) | {} bpm | {} | {} | {} | {} |\n",
            format!("{:02}", i + 1), c.cena, c.clima.nome, c.clima.modo, c.bpm,
            tempo_texto(dur), tempo_texto(acumulado), fmt2(c.tensao), c.clima.instrumentacao
        ));
        acumulado += dur;
    }
    s.push_str(&format!("\nDuração total da trilha: {} ({} cues).\n", tempo_texto(acumulado), cues.len()));
    s
}

pub fn tempo_texto(segundos: f64) -> String {
    let total = segundos.round() as u64;
    format!("{}:{:02}", total / 60, total % 60)
}

/// Curva de tensão: pares (cena, tensão) na ordem do filme/jogo.
pub fn curva_tensao(cues: &[Cue]) -> Vec<(String, f64)> {
    cues.iter().map(|c| (c.cena.clone(), c.tensao)).collect()
}

// ---------- MIDI SMF (Standard MIDI File, formato 0) ----------

fn vlq(mut valor: u32, saida: &mut Vec<u8>) {
    let mut pilha = vec![(valor & 0x7F) as u8];
    valor >>= 7;
    while valor > 0 {
        pilha.push(((valor & 0x7F) | 0x80) as u8);
        valor >>= 7;
    }
    saida.extend(pilha.iter().rev());
}

/// MIDI válido e determinístico: divisão 480 ppq, meta de andamento,
/// programa do clima na melodia, note on/off de todas as vozes.
pub fn midi_bytes(cue: &Cue) -> Vec<u8> {
    const PPQ: u32 = 480;
    let mut eventos: Vec<(u32, u8, [u8; 3])> = Vec::new(); // (tick, ordem, bytes)
    for n in &cue.notas {
        let canal = n.voz; // 0 melodia, 1 baixo, 2 colchão
        let ini = (n.inicio * PPQ as f64).round() as u32;
        let fim = ((n.inicio + n.duracao) * PPQ as f64).round() as u32;
        eventos.push((ini, 1, [0x90 | canal, n.midi, n.velocidade]));
        eventos.push((fim, 0, [0x80 | canal, n.midi, 0]));
    }
    eventos.sort_by_key(|e| (e.0, e.1));
    let mut trilha: Vec<u8> = Vec::new();
    // Meta: nome da trilha + andamento (microssegundos por semínima).
    let nome = format!("{} - {}", cue.cena, cue.clima.nome);
    vlq(0, &mut trilha);
    trilha.extend_from_slice(&[0xFF, 0x03]);
    vlq(nome.len() as u32, &mut trilha);
    trilha.extend_from_slice(nome.as_bytes());
    let micros = 60_000_000u32 / cue.bpm;
    vlq(0, &mut trilha);
    trilha.extend_from_slice(&[0xFF, 0x51, 0x03, (micros >> 16) as u8, (micros >> 8) as u8, micros as u8]);
    for canal in 0..3u8 {
        vlq(0, &mut trilha);
        let programa = if canal == 0 { cue.clima.programa_midi } else if canal == 1 { 43 } else { 48 };
        trilha.extend_from_slice(&[0xC0 | canal, programa]);
    }
    let mut tick_atual = 0u32;
    for (tick, _, bytes) in eventos {
        vlq(tick - tick_atual, &mut trilha);
        tick_atual = tick;
        trilha.extend_from_slice(&bytes);
    }
    vlq(0, &mut trilha);
    trilha.extend_from_slice(&[0xFF, 0x2F, 0x00]); // fim de trilha

    let mut saida: Vec<u8> = Vec::new();
    saida.extend_from_slice(b"MThd");
    saida.extend_from_slice(&6u32.to_be_bytes());
    saida.extend_from_slice(&0u16.to_be_bytes()); // formato 0
    saida.extend_from_slice(&1u16.to_be_bytes()); // uma trilha
    saida.extend_from_slice(&(PPQ as u16).to_be_bytes());
    saida.extend_from_slice(b"MTrk");
    saida.extend_from_slice(&(trilha.len() as u32).to_be_bytes());
    saida.extend_from_slice(&trilha);
    saida
}

// ---------- WAV sintetizado (PCM 16 bits, mono) ----------

pub const TAXA_WAV: u32 = 22050;

/// Sintetiza o cue: seno + harmônico, envelope de ataque/decaimento,
/// mixagem das três vozes normalizada. Sem amostras externas.
pub fn wav_bytes(cue: &Cue) -> Vec<u8> {
    let segundos_por_tempo = 60.0 / cue.bpm as f64;
    let total_seg = cue.duracao_segundos() + 0.25;
    let amostras = (total_seg * TAXA_WAV as f64).ceil() as usize;
    let mut mix = vec![0.0f64; amostras];
    for nota in &cue.notas {
        let freq = 440.0 * 2f64.powf((nota.midi as f64 - 69.0) / 12.0);
        let ini = (nota.inicio * segundos_por_tempo * TAXA_WAV as f64) as usize;
        let dur_amostras = (nota.duracao * segundos_por_tempo * TAXA_WAV as f64) as usize;
        let ganho = match nota.voz { 0 => 0.50, 1 => 0.34, _ => 0.16 } * (nota.velocidade as f64 / 127.0);
        for i in 0..dur_amostras {
            let pos = ini + i;
            if pos >= amostras { break; }
            let t = i as f64 / TAXA_WAV as f64;
            let fracao = i as f64 / dur_amostras.max(1) as f64;
            let envelope = (fracao * 24.0).min(1.0) * (1.0 - fracao).powf(1.4);
            let onda = (2.0 * std::f64::consts::PI * freq * t).sin()
                + 0.30 * (4.0 * std::f64::consts::PI * freq * t).sin();
            mix[pos] += ganho * envelope * onda;
        }
    }
    let pico = mix.iter().fold(0.0f64, |m, v| m.max(v.abs())).max(0.001);
    let escala = 0.85 / pico;
    let dados: Vec<u8> = mix.iter()
        .map(|v| ((v * escala).clamp(-1.0, 1.0) * 32767.0) as i16)
        .flat_map(|s| s.to_le_bytes())
        .collect();
    let mut saida: Vec<u8> = Vec::new();
    saida.extend_from_slice(b"RIFF");
    saida.extend_from_slice(&(36 + dados.len() as u32).to_le_bytes());
    saida.extend_from_slice(b"WAVEfmt ");
    saida.extend_from_slice(&16u32.to_le_bytes());
    saida.extend_from_slice(&1u16.to_le_bytes()); // PCM
    saida.extend_from_slice(&1u16.to_le_bytes()); // mono
    saida.extend_from_slice(&TAXA_WAV.to_le_bytes());
    saida.extend_from_slice(&(TAXA_WAV * 2).to_le_bytes()); // bytes/s
    saida.extend_from_slice(&2u16.to_le_bytes()); // bloco
    saida.extend_from_slice(&16u16.to_le_bytes()); // bits
    saida.extend_from_slice(b"data");
    saida.extend_from_slice(&(dados.len() as u32).to_le_bytes());
    saida.extend_from_slice(&dados);
    saida
}

/// Soma de verificação simples (FNV-1a) para conferir arquivos gerados.
pub fn fnv1a(dados: &[u8]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in dados {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{:016x}", h)
}

/// Número com vírgula decimal (pt-BR), 1 casa.
pub fn fmt1(v: f64) -> String { format!("{:.1}", v).replace('.', ",") }
/// Número com vírgula decimal (pt-BR), 2 casas.
pub fn fmt2(v: f64) -> String { format!("{:.2}", v).replace('.', ",") }
