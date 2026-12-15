//! Servidor web local (só 127.0.0.1) e a página do fosso de orquestra
//! de cinema mudo: cortina, tela, piano, estantes de partitura e
//! maestro — com reprodução WebAudio dos cues gerados pela API.
//! Sem CDN, sem fontes externas: 100% offline.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::{relatorio_demo, TITULO_FILME};
use crate::json::{climas_json, cue_json, demo_json, motivo_json, texto_json};
use crate::nucleo::{folha_de_cues, gerar_cue};
use crate::exemplo::cues_demo;

pub const PORTA_PADRAO: u16 = 8230;
const JSON: &str = "application/json; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 823 · Trilha Sonora — fosso aberto em http://127.0.0.1:{}/ (Ctrl+C fecha a cortina)", porta);
    servir_listener(listener)
}

pub fn servir_listener(listener: TcpListener) -> std::io::Result<()> {
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => { let _ = atender(&mut s); }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn decodificar_percentual(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut saida: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                saida.push(v);
                i += 3;
                continue;
            }
        }
        saida.push(if bytes[i] == b'+' { b' ' } else { bytes[i] });
        i += 1;
    }
    String::from_utf8_lossy(&saida).into_owned()
}

fn parametro(query: &str, nome: &str) -> Option<String> {
    query.split('&').filter_map(|par| par.split_once('='))
        .find(|(k, _)| *k == nome)
        .map(|(_, v)| decodificar_percentual(v))
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 { break; }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.windows(4).any(|w| w == b"\r\n\r\n") || dados.len() > 65_536 { break; }
    }
    let texto = String::from_utf8_lossy(&dados);
    let linha = texto.lines().next().unwrap_or("");
    let mut partes = linha.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let caminho = partes.next().unwrap_or("/");
    let (rota, query) = caminho.split_once('?').unwrap_or((caminho, ""));

    let (status, tipo, corpo) = responder(metodo, rota, query);
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n{}",
        status, tipo, corpo.len(), corpo
    );
    s.write_all(resposta.as_bytes())
}

fn responder(metodo: &str, rota: &str, query: &str) -> (&'static str, &'static str, String) {
    if metodo != "GET" {
        return ("405 Method Not Allowed", JSON, "{\"erro\":\"use GET nesta rota\"}".to_string());
    }
    match rota {
        "/" => ("200 OK", "text/html; charset=utf-8", pagina_html()),
        "/api/health" | "/api/saude" => ("200 OK", JSON, format!(
            "{{\"status\":\"ok\",\"agente\":\"ARA 823 · Trilha Sonora\",\"versao\":\"1.0.0\",\"local\":true,\"porta\":{}}}", PORTA_PADRAO
        )),
        "/api/demo" => ("200 OK", JSON, demo_json()),
        "/api/climas" => ("200 OK", JSON, climas_json()),
        "/api/cue" => {
            let clima = parametro(query, "clima").unwrap_or_else(|| "misterio".to_string());
            let cena = parametro(query, "cena").unwrap_or_else(|| "Cena sem título".to_string());
            let semente: u64 = parametro(query, "seed").and_then(|v| v.parse().ok()).unwrap_or(823);
            let compassos: u32 = parametro(query, "compassos").and_then(|v| v.parse().ok()).unwrap_or(4);
            let intensidade: f64 = parametro(query, "intensidade").and_then(|v| v.replace(',', ".").parse().ok()).unwrap_or(0.6);
            match gerar_cue(&cena, &clima, semente, compassos, intensidade) {
                Ok(cue) => ("200 OK", JSON, cue_json(&cue)),
                Err(e) => ("400 Bad Request", JSON, format!("{{\"erro\":{}}}", texto_json(&e))),
            }
        }
        "/api/leitmotif" => {
            let personagem = parametro(query, "personagem").unwrap_or_else(|| "Marina".to_string());
            ("200 OK", JSON, motivo_json(&personagem))
        }
        "/api/folha" => ("200 OK", "text/markdown; charset=utf-8", folha_de_cues(TITULO_FILME, &cues_demo())),
        "/api/demo.txt" => ("200 OK", "text/plain; charset=utf-8", relatorio_demo()),
        _ => ("404 Not Found", JSON, "{\"erro\":\"rota não encontrada neste fosso\"}".to_string()),
    }
}

fn pagina_html() -> String {
    PAGINA.to_string()
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 823 · Trilha Sonora — o fosso do cinema mudo</title>
<style>
  *{box-sizing:border-box}
  body{margin:0;background:#0d0a18;color:#f3e5c3;font-family:Georgia,'Times New Roman',serif}
  .cortina{height:64px;background:
    radial-gradient(circle at 30px -18px,transparent 44px,#7a1626 45px) 0 0/60px 64px repeat-x,
    linear-gradient(#8f1d30,#5c0f1e);border-bottom:6px solid #c9a24d;position:relative}
  .cortina::after{content:"";position:absolute;inset:auto 0 -14px 0;height:14px;
    background:radial-gradient(circle at 10px -4px,#c9a24d 5px,transparent 6px) 0 0/20px 14px repeat-x}
  header{text-align:center;padding:26px 16px 4px}
  h1{margin:0;font-size:34px;letter-spacing:2px;font-variant:small-caps}
  .slogan{font-style:italic;color:#b9a8d9;margin:6px 0 0}
  .tela{max-width:880px;margin:18px auto 0;background:linear-gradient(#efe6cf,#ddd0ae);
    color:#241b33;border:10px solid #2a1f45;border-radius:6px;padding:18px 22px;
    box-shadow:0 0 70px rgba(243,229,195,.28);text-align:center}
  .tela .filme{font-variant:small-caps;letter-spacing:3px;font-size:15px;color:#5c4a7a}
  .tela .cena{font-size:27px;margin:8px 0 4px}
  .tela .detalhe{font-style:italic;color:#4a3a63}
  .controles{display:flex;flex-wrap:wrap;gap:10px;justify-content:center;align-items:end;
    max-width:880px;margin:18px auto 0;padding:0 16px}
  label{display:flex;flex-direction:column;gap:4px;font-size:13px;color:#b9a8d9;letter-spacing:1px}
  select,input{background:#1d1533;color:#f3e5c3;border:1px solid #c9a24d;border-radius:4px;
    padding:8px 10px;font-family:inherit;font-size:15px}
  button{background:#7a1626;color:#f3e5c3;border:2px solid #c9a24d;border-radius:999px;
    padding:10px 22px;font-family:inherit;font-size:16px;cursor:pointer}
  button:hover{background:#8f1d30}
  button.secundario{background:#241b45}
  .fosso{max-width:980px;margin:22px auto 0;padding:26px 18px 10px;position:relative;
    background:linear-gradient(#1a1230,#120c24);border-top:4px solid #c9a24d;border-radius:0 0 18px 18px}
  .fosso::before{content:"FOSSO DA ORQUESTRA";position:absolute;top:-13px;left:50%;
    transform:translateX(-50%);background:#0d0a18;padding:0 14px;letter-spacing:4px;
    font-size:13px;color:#c9a24d}
  .palco-fosso{display:flex;gap:22px;align-items:flex-end;justify-content:space-between;flex-wrap:wrap}
  .piano{flex:1 1 340px}
  .piano .tampa{height:26px;background:linear-gradient(100deg,#241407,#3a2410);border-radius:6px 6px 0 0;
    transform:skewX(-8deg);margin:0 8px}
  .teclas{display:flex;background:#17100a;padding:8px;border-radius:0 0 8px 8px;position:relative}
  .branca{flex:1;height:104px;background:linear-gradient(#fffdf4,#e8dfc8);border:1px solid #b8ab8c;
    border-radius:0 0 4px 4px;cursor:pointer;padding:0}
  .branca.tocando{background:#e8c877}
  .preta{position:absolute;top:8px;width:4.6%;height:62px;background:#14100c;border:1px solid #000;
    border-radius:0 0 3px 3px;cursor:pointer;padding:0;z-index:2}
  .preta.tocando{background:#7a1626}
  .estantes{display:flex;gap:14px;flex:1 1 300px;justify-content:center}
  .estante{text-align:center}
  .folha{background:#f7efda;color:#241b33;width:128px;min-height:150px;padding:10px 8px;
    transform:perspective(300px) rotateX(14deg);box-shadow:0 8px 16px rgba(0,0,0,.5);
    font-size:11px;line-height:1.5;text-align:left}
  .folha b{display:block;text-align:center;font-size:12px;margin-bottom:6px}
  .pauta{height:22px;border-bottom:1px solid #cbbf9e;position:relative}
  .pauta i{position:absolute;bottom:2px;width:7px;height:7px;border-radius:50%;background:#241b33}
  .haste{width:4px;height:56px;background:#3a2c18;margin:0 auto}
  .pe{width:64px;height:6px;background:#3a2c18;margin:0 auto;border-radius:3px}
  .maestro{text-align:center;flex:0 0 120px}
  .maestro .cabeca{width:34px;height:34px;border-radius:50%;background:#e8c39a;margin:0 auto}
  .maestro .fraque{width:56px;height:78px;background:#141021;margin:-4px auto 0;
    clip-path:polygon(22% 0,78% 0,100% 100%,60% 100%,50% 46%,40% 100%,0 100%)}
  .maestro .batuta{width:74px;height:3px;background:#f3e5c3;transform-origin:6px 50%;
    transform:rotate(-24deg);margin:-64px 0 0 74px;border-radius:2px}
  .maestro.regendo .batuta{animation:rege .5s ease-in-out infinite alternate}
  @keyframes rege{from{transform:rotate(-38deg)}to{transform:rotate(6deg)}}
  .maestro p{font-size:12px;color:#b9a8d9;margin:44px 0 0}
  .tensao{max-width:880px;margin:24px auto;padding:0 16px}
  .tensao h2{font-variant:small-caps;letter-spacing:2px;font-size:19px;color:#c9a24d}
  .curva{display:flex;align-items:flex-end;gap:8px;height:120px;border-bottom:2px solid #c9a24d}
  .barra{flex:1;background:linear-gradient(#e8c877,#7a1626);border-radius:4px 4px 0 0;position:relative;min-height:4px}
  .barra span{position:absolute;top:-20px;left:50%;transform:translateX(-50%);font-size:12px}
  .rotulos{display:flex;gap:8px}
  .rotulos div{flex:1;text-align:center;font-size:11px;color:#b9a8d9;padding-top:5px}
  .folha-cues{max-width:880px;margin:0 auto 34px;padding:0 16px}
  .folha-cues table{width:100%;border-collapse:collapse;font-size:14px}
  .folha-cues td,.folha-cues th{border-bottom:1px solid #3a2f55;padding:7px 6px;text-align:left}
  .folha-cues tr{cursor:pointer}
  .folha-cues tr:hover td{background:#1d1533}
  footer{text-align:center;color:#8d7cb3;font-size:13px;padding:0 16px 30px;font-style:italic}
  @media(max-width:640px){.maestro{display:none}h1{font-size:26px}}
</style>
</head>
<body>
<div class="cortina" aria-hidden="true"></div>
<header>
  <h1>ARA 823 · Trilha Sonora</h1>
  <p class="slogan">música sob medida para cenas e jogos — composta no fosso, sem sair da máquina</p>
</header>

<section class="tela" aria-live="polite">
  <div class="filme">em cartaz · o farol de vidro</div>
  <div class="cena" id="cena">O porão do farol</div>
  <div class="detalhe" id="detalhe">carregando o cue da API local…</div>
</section>

<div class="controles">
  <label>Clima da cena
    <select id="clima"></select>
  </label>
  <label>Título da cena
    <input id="titulo" value="O porão do farol" size="22">
  </label>
  <label>Semente
    <input id="seed" type="number" value="828" min="0" style="width:90px">
  </label>
  <label>Intensidade
    <input id="intensidade" type="range" min="0" max="100" value="95">
  </label>
  <button id="tocar">▶ Tocar o cue</button>
  <button id="motivo" class="secundario">Leitmotif da Marina</button>
</div>

<section class="fosso">
  <div class="palco-fosso">
    <div class="piano" aria-label="Piano do fosso: clique nas teclas">
      <div class="tampa"></div>
      <div class="teclas" id="teclas"></div>
    </div>
    <div class="estantes" id="estantes" aria-hidden="true"></div>
    <div class="maestro" id="maestro" aria-hidden="true">
      <div class="cabeca"></div><div class="fraque"></div><div class="batuta"></div>
      <p>o maestro</p>
    </div>
  </div>
</section>

<section class="tensao">
  <h2>Curva de tensão do filme</h2>
  <div class="curva" id="curva"></div>
  <div class="rotulos" id="rotulos"></div>
</section>

<section class="folha-cues">
  <h2 style="font-variant:small-caps;letter-spacing:2px;font-size:19px;color:#c9a24d">Folha de cues — clique numa cena para tocar</h2>
  <table><thead><tr><th>#</th><th>Cena</th><th>Clima (modo)</th><th>Andamento</th><th>Tensão</th></tr></thead>
  <tbody id="cues"></tbody></table>
</section>

<footer>ARA 823 · Trilha Sonora — 100% local em 127.0.0.1:8230 · MIDI e WAV pela CLI: <code>ara823 gerar --clima terror --midi cue.mid --wav cue.wav</code></footer>

<script>
"use strict";
const $ = id => document.getElementById(id);
let audio = null, cueAtual = null, tocandoAte = 0;
function contexto(){ if(!audio) audio = new (window.AudioContext||window.webkitAudioContext)(); return audio; }
function frequencia(midi){ return 440*Math.pow(2,(midi-69)/12); }
function soar(midi, quando, duracao, ganho, tipo){
  const ctx = contexto(), osc = ctx.createOscillator(), g = ctx.createGain();
  osc.type = tipo; osc.frequency.value = frequencia(midi);
  g.gain.setValueAtTime(0, quando);
  g.gain.linearRampToValueAtTime(ganho, quando+0.02);
  g.gain.exponentialRampToValueAtTime(0.0001, quando+Math.max(duracao,0.08));
  osc.connect(g).connect(ctx.destination); osc.start(quando); osc.stop(quando+duracao+0.05);
}
function tocarCue(cue){
  const ctx = contexto(), spb = 60/cue.bpm, t0 = ctx.currentTime + 0.06;
  cue.notas.forEach(n=>{
    const ganho = n.voz===0 ? 0.20 : n.voz===1 ? 0.14 : 0.055;
    soar(n.midi, t0 + n.inicio*spb, n.duracao*spb, ganho*(n.velocidade/127), n.voz===2 ? "sine" : "triangle");
    acenderTecla(n.midi, (t0 + n.inicio*spb - ctx.currentTime)*1000);
  });
  $("maestro").classList.add("regendo");
  clearTimeout(tocandoAte);
  tocandoAte = setTimeout(()=>$("maestro").classList.remove("regendo"), cue.duracao_segundos*1000+200);
}
// Piano de duas oitavas (Dó3–Si4), clicável.
const teclasEl = $("teclas"), mapaTeclas = {};
(function montarPiano(){
  const brancas = [0,2,4,5,7,9,11], pretas = {0:1,1:3,3:6,4:8,5:10};
  let indiceBranca = 0;
  for(let oitava=0; oitava<2; oitava++){
    brancas.forEach((semi,i)=>{
      const midi = 48 + oitava*12 + semi;
      const b = document.createElement("button");
      b.className = "branca"; b.title = "MIDI " + midi;
      b.onclick = ()=>soar(midi, contexto().currentTime, 0.7, 0.22, "triangle");
      teclasEl.appendChild(b); mapaTeclas[midi] = b;
      if(pretas[i] !== undefined){
        const pm = 48 + oitava*12 + pretas[i];
        const p = document.createElement("button");
        p.className = "preta"; p.title = "MIDI " + pm;
        p.style.left = "calc(" + ((indiceBranca+1)/14*100) + "% - 2.3%)";
        p.onclick = ()=>soar(pm, contexto().currentTime, 0.7, 0.22, "triangle");
        teclasEl.appendChild(p); mapaTeclas[pm] = p;
      }
      indiceBranca++;
    });
  }
})();
function acenderTecla(midi, atrasoMs){
  const tecla = mapaTeclas[midi]; if(!tecla) return;
  setTimeout(()=>{ tecla.classList.add("tocando"); setTimeout(()=>tecla.classList.remove("tocando"), 240); }, Math.max(atrasoMs,0));
}
function desenharEstantes(cue){
  const melodia = cue.notas.filter(n=>n.voz===0).slice(0,24);
  $("estantes").innerHTML = [0,1].map(parte=>{
    const notas = melodia.slice(parte*12,(parte+1)*12);
    let pautas = "";
    for(let linha=0; linha<4; linha++){
      const daLinha = notas.slice(linha*3, linha*3+3);
      pautas += '<div class="pauta">' + daLinha.map((n,i)=>
        '<i style="left:'+(12+i*34)+'px;bottom:'+Math.max(0,Math.min(16,(n.midi-55)))+'px"></i>').join("") + "</div>";
    }
    return '<div class="estante"><div class="folha"><b>' + (parte===0 ? cue.clima_nome : cue.bpm+" bpm") +
      "</b>" + pautas + '</div><div class="haste"></div><div class="pe"></div></div>';
  }).join("");
}
async function buscarCue(){
  const q = new URLSearchParams({clima:$("clima").value, cena:$("titulo").value,
    seed:$("seed").value||"823", intensidade:($("intensidade").value/100).toFixed(2)});
  const r = await fetch("/api/cue?" + q); cueAtual = await r.json();
  $("cena").textContent = cueAtual.cena;
  $("detalhe").textContent = cueAtual.clima_nome + " · modo " + cueAtual.modo + " · " + cueAtual.bpm +
    " bpm · tônica " + cueAtual.tonica_nome + " · tensão " + cueAtual.tensao.toFixed(2).replace(".",",") +
    " · " + cueAtual.instrumentacao;
  desenharEstantes(cueAtual);
  return cueAtual;
}
$("tocar").onclick = async ()=>{ tocarCue(await buscarCue()); };
["clima","seed","intensidade"].forEach(id=>$(id).addEventListener("change", buscarCue));
$("titulo").addEventListener("change", buscarCue);
$("motivo").onclick = async ()=>{
  const m = await (await fetch("/api/leitmotif?personagem=Marina")).json();
  const ctx = contexto(); let t = ctx.currentTime + 0.06;
  m.notas.forEach((n,i)=>{ soar(n.midi, t, m.duracoes[i]*0.55, 0.22, "triangle");
    acenderTecla(n.midi,(t-ctx.currentTime)*1000); t += m.duracoes[i]*0.55; });
  $("cena").textContent = "Leitmotif de Marina";
  $("detalhe").textContent = m.notas.map(n=>n.nome).join(" · ") +
    " — inversão: " + m.inversao.map(n=>n.nome).join(" · ");
};
(async function iniciar(){
  const dados = await (await fetch("/api/climas")).json();
  $("clima").innerHTML = dados.climas.map(c=>'<option value="'+c.id+'">'+c.nome+" ("+c.modo+")</option>").join("");
  $("clima").value = "terror";
  const demo = await (await fetch("/api/demo")).json();
  $("curva").innerHTML = demo.cues.map(c=>'<div class="barra" style="height:'+Math.round(c.tensao*100)+
    '%"><span>'+c.tensao.toFixed(2).replace(".",",")+"</span></div>").join("");
  $("rotulos").innerHTML = demo.cues.map((c,i)=>"<div>"+(i+1)+" · "+c.clima_nome+"</div>").join("");
  $("cues").innerHTML = demo.cues.map((c,i)=>'<tr data-i="'+i+'"><td>'+(i+1)+"</td><td>"+c.cena+
    "</td><td>"+c.clima_nome+" ("+c.modo+")</td><td>"+c.bpm+" bpm</td><td>"+
    c.tensao.toFixed(2).replace(".",",")+"</td></tr>").join("");
  document.querySelectorAll("#cues tr").forEach(tr=>tr.onclick = ()=>{
    const c = demo.cues[+tr.dataset.i];
    $("clima").value = c.clima; $("titulo").value = c.cena;
    $("seed").value = 823 + (+tr.dataset.i);
    $("intensidade").value = 70;
    buscarCue().then(tocarCue);
  });
  await buscarCue();
})();
</script>
</body>
</html>
"##;
