# Changelog — ARA 823 · Trilha Sonora

## 1.0.0 — 2026-12-15

- Primeira versão: música sob medida para cenas e jogos, 100% local,
  em Rust (só stdlib, sem crates externas).
- Mapa de oito climas (aventura, ternura, mistério, tensão, tristeza,
  triunfo, comédia, terror) com modo/escala, faixa de andamento,
  instrumentação sugerida, programa MIDI e tensão típica.
- Geração determinística de cues por semente: melodia na escala do
  clima, baixo tônica/dominante e colchão de tríades, com resolução
  final; tensão da cena a partir do clima e da intensidade declarada.
- Leitmotif por personagem (hash do nome, dórico sobre Ré) com
  inversão, aumentação e retrógrado.
- Curva de tensão e folha de cues (cue sheet) em Markdown com timecode
  acumulado.
- Exportação real: MIDI SMF formato 0 (480 ppq, meta de andamento,
  três canais) e WAV sintetizado (PCM 16 bits mono, 22050 Hz).
- CLI: `demo` determinística (O Farol de Vidro, 8 cenas), `climas`,
  `cues`, `gerar` (`--clima/--cena/--seed/--compassos/--intensidade/
  --midi/--wav`), `leitmotif`, `grafico`, `serve`, `--version`, `--help`.
- Fosso de orquestra de cinema mudo em `127.0.0.1:8230`: cortina, tela,
  piano clicável que acende durante a reprodução WebAudio, estantes de
  partitura, maestro regendo, curva de tensão e folha de cues clicável.
- API JSON local: `/api/health`, `/api/climas`, `/api/demo`, `/api/cue`,
  `/api/leitmotif`, `/api/folha`, `/api/demo.txt`.
- `assets/grafico.svg` gerado pelo próprio código e conferido byte a
  byte no CI; `demo.gif`/`print.png` (820×460) gerados com PIL a partir
  da saída real da demo (`tools/make_assets.py`).
