<p align="center">
  <img src="assets/logo.svg" width="120" alt="Logo do ARA 823 · Trilha Sonora: cortina de cinema, tela do Farol de Vidro, piano e maestro no fosso">
</p>

# ARA 823 · Trilha Sonora

> **A cena pede um clima; o fosso responde com um cue.**

![Demonstração do ARA 823 · Trilha Sonora: o maestro rege no fosso, as notas sobem e o piano acende tecla a tecla](assets/demo.gif)

`Rust (só stdlib)` · `100% local e privado` · `127.0.0.1:8230` · `sem crates externas` · `MIT`

Música sob medida para cenas e jogos, composta inteira na sua máquina:
um **mapa de oito climas** (modo/escala, andamento e instrumentação
sugerida), **cues determinísticos** gerados por semente, **leitmotif**
por personagem com variações, **curva de tensão** do filme ou do jogo,
**folha de cues** exportável e exportação de verdade — **MIDI SMF**
válido e **WAV sintetizado** — sem amostras, sem nuvem, sem conta e
sem telemetria. É o agente **823** da família ARA, na família 8xx de
criação e mídia.

![Print do fosso de orquestra do ARA 823 com a cena do clímax, o leitmotif da Marina e a curva de tensão](assets/print.png)

![Gráfico SVG da curva de tensão de O Farol de Vidro, com os oito cues marcados](assets/grafico.svg)

## O mapa de climas

Cada clima é uma receita: modo, faixa de andamento, instrumentação e
tensão típica. `./bin/ara823 climas` lista todos:

| Clima | Modo | Andamento | Tensão típica | Instrumentação sugerida |
|---|---|---|---|---|
| Aventura | jônio (maior) | 112–132 bpm | 0,45 | trompas, cordas em ostinato, tímpanos |
| Ternura | lídio | 60–76 bpm | 0,15 | piano solo, violoncelo, harpa em arpejos |
| Mistério | dórico | 72–92 bpm | 0,55 | clarinete baixo, vibrafone, cordas em pizzicato |
| Tensão | frígio | 120–148 bpm | 0,85 | cordas em tremolo, piano preparado, percussão seca |
| Tristeza | eólio (menor natural) | 52–68 bpm | 0,30 | violoncelo solo, piano espaçado, coro sem palavras |
| Triunfo | mixolídio | 100–120 bpm | 0,35 | metais em bloco, coro, caixa e pratos |
| Comédia | jônio com cromatismo | 126–150 bpm | 0,25 | fagote, xilofone, cordas em pizzicato rápido |
| Terror | lócrio | 44–60 bpm | 0,95 | cordas em glissando, piano grave, silêncio calculado |

A tensão de uma cena mistura a tensão típica do clima (60%) com a
intensidade dramática que você declara (40%) — é esse número que desenha
a curva do filme.

## Demonstração (valores reais)

`./bin/ara823 demo` compõe a trilha de um filme fictício, **O Farol de
Vidro**, com oito cenas fixas (sementes 823–830). É determinística e
offline: os mesmos valores em qualquer máquina ou clone.

| # | Cena | Clima (modo) | Andamento | Tônica | Notas | Duração | Início | Tensão |
|---|---|---|---|---|---|---|---|---|
| 01 | Abertura: o barco chega | Aventura (jônio) | 112 bpm | Fá#3 | 47 (27 de melodia) | 0:09 | 0:00 | 0,49 |
| 02 | Marina encontra o faroleiro | Ternura (lídio) | 66 bpm | Ré3 | 46 (26) | 0:15 | 0:09 | 0,23 |
| 03 | Uma chave sem fechadura | Mistério (dórico) | 79 bpm | Sol3 | 45 (25) | 0:12 | 0:23 | 0,57 |
| 04 | Perseguição no quebra-mar | Tensão (frígio) | 122 bpm | Dó3 | 49 (29) | 0:08 | 0:35 | 0,87 |
| 05 | A carta que não chegou | Tristeza (eólio) | 68 bpm | Fá3 | 43 (23) | 0:14 | 0:43 | 0,38 |
| 06 | O porão do farol | Terror (lócrio) | 45 bpm | Ré#3 | 47 (27) | 0:21 | 0:57 | 0,95 |
| 07 | A luz volta a girar | Triunfo (mixolídio) | 117 bpm | Fá#3 | 46 (26) | 0:08 | 1:19 | 0,53 |
| 08 | Créditos sobre o mar calmo | Ternura (lídio) | 64 bpm | Dó#3 | 44 (24) | 0:15 | 1:27 | 0,17 |

Duração total da trilha: **1:42 (101,8 s)**. A curva de tensão sobe até
o clímax de terror (**0,95** no cue 06) e desce para os créditos
(**0,17**) — o arco clássico, visível no `grafico.svg` acima.

O leitmotif da protagonista nasce do nome dela (hash estável, modo
dórico sobre Ré) e vem com as três variações clássicas:

```text
Leitmotif de Marina: Ré4 · Fá4 · Lá4 · Si4 · Lá4 (durações 1,0, 0,5, 0,5, 1,0, 2,0 tempos)
  inversão:    Ré4 · Si3 · Sol3 · Fá3 · Sol3
  aumentação:  Ré4 · Fá4 · Lá4 · Si4 · Lá4 (durações 2,0, 1,0, 1,0, 2,0, 4,0 tempos)
  retrógrado:  Lá4 · Si4 · Lá4 · Fá4 · Ré4
```

E a exportação do cue do clímax, conferida byte a byte:

```text
Exportação do cue 06 (O porão do farol): MIDI SMF 479 bytes (fnv1a e925c76e0270925f), WAV 951870 bytes, 22050 Hz mono 16 bits (fnv1a ade19b7fcd30dcdb)
```

## Como o cue é gerado

Nada de placeholder: a melodia passeia pela escala do clima em colcheias
(passos curtos, terças, saltos de quinta raros, respiros) e resolve na
oitava da tônica no último compasso; o baixo marca tônica e dominante;
o colchão sustenta a tríade do compasso (I–IV–V–I). A mesma semente
gera sempre o mesmo cue — troque a semente para ouvir outra tomada da
mesma cena. O MIDI é um SMF formato 0 de verdade (480 ppq, meta de
andamento, programa General MIDI do clima na melodia, três canais), e o
WAV é sintetizado nota a nota (seno + harmônico, envelope de ataque e
decaimento, mixagem normalizada, PCM 16 bits mono a 22050 Hz).

## Como rodar

Pré-requisito: Rust (cargo) — só a stdlib, nada para baixar.

```sh
./bin/ara823 demo        # a trilha de O Farol de Vidro, valores fixos
./bin/ara823 climas      # mapa de climas
./bin/ara823 cues        # folha de cues (cue sheet) em Markdown
./bin/ara823 gerar --clima terror --cena "O porão do farol" --seed 828 \
    --intensidade 0,95 --midi cue.mid --wav cue.wav
./bin/ara823 leitmotif Marina
./bin/ara823 grafico assets/grafico.svg
./bin/ara823 serve       # fosso de orquestra em http://127.0.0.1:8230
./bin/ara823 --help
```

Opções de `gerar`: `--clima`, `--cena`, `--seed`, `--compassos` (1–32),
`--intensidade` (0–1), `--midi caminho`, `--wav caminho`.

## Interface web: o fosso do cinema mudo

`./bin/ara823 serve` abre, só em `127.0.0.1:8230`, o fosso de orquestra
de um cinema mudo: cortina com franja dourada, a tela com a cena em
cartaz, o piano de duas oitavas (clicável, e acende sozinho durante a
reprodução), as estantes com a partitura do cue e o maestro regendo
enquanto o cue toca via **WebAudio** — as notas vêm da API local, sem
nenhum arquivo de áudio. Troque clima, título, semente e intensidade e
toque de novo; clique numa linha da folha de cues para ouvir aquela
cena; o botão do leitmotif toca o tema da Marina. A curva de tensão do
filme fica desenhada logo abaixo do fosso.

## API JSON local

| Rota | O que devolve |
|---|---|
| `GET /api/health` (ou `/api/saude`) | status, agente, versão, porta |
| `GET /api/climas` | os oito climas com modo, andamento e instrumentação |
| `GET /api/demo` | os oito cues de O Farol de Vidro, com todas as notas |
| `GET /api/cue?clima=terror&cena=...&seed=828&compassos=4&intensidade=0,95` | um cue gerado, nota a nota |
| `GET /api/leitmotif?personagem=Marina` | tema e variações (inversão, aumentação, retrógrado) |
| `GET /api/folha` | a folha de cues em Markdown |
| `GET /api/demo.txt` | a demonstração em texto puro |

## Testes

```sh
cargo test        # ou: make test
make check        # testes + grafico.svg conferido byte a byte
```

São **11 testes** cobrindo o mapa de climas, a geração determinística
na escala do clima, o leitmotif e suas variações, a validade do MIDI
SMF (cabeçalho, trilha, meta de andamento, fim de trilha) e do WAV
(PCM, taxa, duração, não-silêncio), a folha de cues, a curva de tensão,
a demo, o gráfico e o servidor (health, página, cue, leitmotif, 404 e
400). O CI (`.github/workflows/ci.yml`, ubuntu-24.04) roda os testes, a
demo, os comandos de domínio e confere o `grafico.svg` byte a byte.

## Privacidade

Tudo roda na sua máquina: o servidor escuta apenas em `127.0.0.1`, não
há rede externa, conta, telemetria, fonte ou CDN. Suas cenas, sementes e
personagens nunca saem do computador.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja `LICENSE`.
