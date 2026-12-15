#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) desenhando o fosso
de orquestra do cinema mudo com os valores reais da demo do ARA 823
(lidos da saída do binário): cortina, tela com a cena do clímax,
piano, estantes, maestro regendo e a curva de tensão. No GIF a batuta
rege, as notas sobem do fosso e uma tecla acende por vez."""
import math
import pathlib
import re
import subprocess

from PIL import Image, ImageDraw, ImageFont

RAIZ = pathlib.Path(__file__).resolve().parent.parent
W, H = 820, 460

FUNDO = (13, 10, 24)
CORTINA = (122, 22, 38)
CORTINA_ESCURA = (92, 15, 30)
OURO = (201, 162, 77)
CREME = (243, 229, 195)
TELA = (239, 230, 207)
TINTA = (36, 27, 51)
LILAS = (185, 168, 217)
FOSSO = (26, 18, 48)
MADEIRA = (58, 36, 16)
PELE = (232, 195, 154)


def fonte(tamanho, negrito=False):
    nome = "DejaVuSerif-Bold.ttf" if negrito else "DejaVuSerif.ttf"
    caminho = f"/usr/share/fonts/truetype/dejavu/{nome}"
    if pathlib.Path(caminho).exists():
        return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def valores_demo():
    saida = subprocess.run(
        [str(RAIZ / "bin" / "ara823"), "demo"],
        capture_output=True, text=True, check=True,
    ).stdout
    cues = []
    for m in re.finditer(
        r"^\s+(\d\d) (.+?) — (\w+) \((.+?)\), (\d+) bpm, tônica (\S+), (\d+) notas.*tensão ([\d,]+)$",
        saida, re.M,
    ):
        cues.append({
            "n": m.group(1), "cena": m.group(2), "clima": m.group(3),
            "modo": m.group(4), "bpm": m.group(5), "tonica": m.group(6),
            "notas": m.group(7), "tensao": float(m.group(8).replace(",", ".")),
            "tensao_txt": m.group(8),
        })
    total = re.search(r"Duração total da trilha: (\S+) \(([\d,]+) s\)", saida)
    motivo = re.search(r"Leitmotif de Marina: (.+?) \(", saida).group(1)
    assert len(cues) == 8, cues
    return cues, total.group(1), motivo


CUES, TOTAL, MOTIVO = valores_demo()
CLIMAX = CUES[5]


def centro(d, x, y, texto, f, cor):
    d.text((x, y), texto, font=f, fill=cor, anchor="mm")


def desenhar(quadro=0, total_quadros=12):
    img = Image.new("RGB", (W, H), FUNDO)
    d = ImageDraw.Draw(img, "RGBA")
    # Cortina com lambrequim ondulado e franja dourada.
    d.rectangle([0, 0, W, 46], fill=CORTINA_ESCURA)
    for i in range(15):
        cx = i * 58
        d.pieslice([cx - 6, 8, cx + 52, 84], 0, 180, fill=CORTINA)
    d.rectangle([0, 44, W, 50], fill=OURO)
    for x in range(10, W, 20):
        d.ellipse([x - 4, 50, x + 4, 58], fill=OURO)
    # Título.
    centro(d, W // 2, 84, "ARA 823 · TRILHA SONORA", fonte(27, True), CREME)
    centro(d, W // 2, 110, "música sob medida para cenas e jogos", fonte(15), LILAS)
    # Tela do cinema com a cena do clímax.
    d.rounded_rectangle([196, 126, 624, 252], 8, fill=TELA, outline=(42, 31, 69), width=9)
    centro(d, 410, 150, "EM CARTAZ · O FAROL DE VIDRO", fonte(13, True), (92, 74, 122))
    centro(d, 410, 186, CLIMAX["cena"], fonte(29, True), TINTA)
    centro(d, 410, 222,
           f"{CLIMAX['clima']} · modo {CLIMAX['modo']} · {CLIMAX['bpm']} bpm · "
           f"tensão {CLIMAX['tensao_txt']}",
           fonte(15), (74, 58, 99))
    # Curva de tensão à direita da tela.
    x0, y_base, largura = 648, 252, 150
    d.text((x0, 126), "tensão", font=fonte(13, True), fill=OURO)
    pontos = []
    for i, c in enumerate(CUES):
        x = x0 + 8 + i * (largura - 16) / 7
        y = y_base - c["tensao"] * 96
        pontos.append((x, y))
    d.line(pontos, fill=(232, 200, 119), width=3)
    for i, (x, y) in enumerate(pontos):
        cor = CORTINA if i == 5 else CREME
        d.ellipse([x - 5, y - 5, x + 5, y + 5], fill=cor, outline=OURO, width=2)
    d.line([x0, y_base, x0 + largura, y_base], fill=OURO, width=2)
    centro(d, x0 + largura // 2, y_base + 16, f"trilha de {TOTAL}", fonte(13), LILAS)
    # Leitmotif à esquerda.
    d.text((28, 140), "Leitmotif", font=fonte(15, True), fill=OURO)
    d.text((28, 162), "de Marina:", font=fonte(14), fill=CREME)
    for i, nota in enumerate(MOTIVO.split(" · ")):
        d.text((28, 186 + i * 20), f"♪ {nota}", font=fonte(15), fill=LILAS)
    # Fosso.
    d.rectangle([0, 286, W, H], fill=FOSSO)
    d.rectangle([0, 286, W, 290], fill=OURO)
    d.rectangle([W // 2 - 190, 276, W // 2 + 190, 296], fill=FUNDO)
    centro(d, W // 2, 286, "F O S S O   D A   O R Q U E S T R A", fonte(13, True), OURO)
    # Piano à esquerda, com tecla acesa conforme o quadro.
    d.polygon([(36, 322), (330, 306), (352, 330), (52, 344)], fill=MADEIRA)
    d.rectangle([44, 344, 344, 430], fill=(23, 16, 10))
    n_brancas = 14
    largura_tecla = 292 / n_brancas
    acesa = quadro % n_brancas
    for i in range(n_brancas):
        x = 48 + i * largura_tecla
        cor = (232, 200, 119) if i == acesa else (255, 253, 244)
        d.rectangle([x + 1, 350, x + largura_tecla - 1, 424], fill=cor, outline=(184, 171, 140))
    for i in range(n_brancas - 1):
        if i % 7 in (2, 6):
            continue
        x = 48 + (i + 1) * largura_tecla
        d.rectangle([x - 6, 350, x + 6, 392], fill=(20, 16, 12))
    # Estantes de partitura no meio.
    for j, rotulo in enumerate([CLIMAX["clima"], f"{CLIMAX['bpm']} bpm"]):
        cx = 428 + j * 118
        d.polygon([(cx - 48, 322), (cx + 48, 322), (cx + 40, 404), (cx - 40, 404)],
                  fill=(247, 239, 218), outline=(160, 140, 100))
        centro(d, cx, 338, rotulo, fonte(14, True), TINTA)
        for linha in range(4):
            y = 356 + linha * 12
            d.line([cx - 36, y, cx + 36, y], fill=(203, 191, 158), width=1)
            for k in range(3):
                nx = cx - 26 + k * 24 + ((quadro + linha + k) % 3) * 3
                d.ellipse([nx - 4, y - 6, nx + 4, y + 1], fill=TINTA)
        d.line([cx, 404, cx, 436], fill=MADEIRA, width=5)
        d.line([cx - 30, 440, cx + 30, 440], fill=MADEIRA, width=5)
    # Maestro à direita, batuta regendo.
    mx = 700
    d.ellipse([mx - 17, 318, mx + 17, 352], fill=PELE)
    d.polygon([(mx - 26, 354), (mx + 26, 354), (mx + 38, 442), (mx + 10, 442),
               (mx, 392), (mx - 10, 442), (mx - 38, 442)], fill=(13, 10, 24),
              outline=(58, 47, 85))
    angulo = -0.9 + 0.75 * (0.5 + 0.5 * math.sin(quadro / total_quadros * 2 * math.pi))
    bx, by = mx + 24, 372
    d.line([bx, by, bx + 54 * math.cos(angulo), by + 54 * math.sin(angulo)],
           fill=CREME, width=4)
    centro(d, mx, 452 - 6, "", fonte(12), LILAS)
    # Notas subindo do fosso.
    for i in range(6):
        progresso = ((quadro + i * 2) % total_quadros) / total_quadros
        nx = 120 + i * 108 + 14 * math.sin(progresso * 6 + i)
        ny = 300 - progresso * 44
        d.text((nx, ny), "♪" if i % 2 else "♩", font=fonte(20, True),
               fill=(232, 200, 119, int(230 * (1 - progresso))))
    d.rectangle([W // 2 - 190, 276, W // 2 + 190, 296], fill=FUNDO)
    centro(d, W // 2, 286, "F O S S O   D A   O R Q U E S T R A", fonte(13, True), OURO)
    return img


def main():
    assets = RAIZ / "assets"
    assets.mkdir(exist_ok=True)
    desenhar(quadro=3).save(assets / "print.png")
    quadros = [desenhar(quadro=i) for i in range(12)]
    quadros[0].save(
        assets / "demo.gif", save_all=True, append_images=quadros[1:],
        duration=160, loop=0,
    )
    print(f"print.png e demo.gif (820x460, 12 quadros) gerados; "
          f"clímax {CLIMAX['cena']} {CLIMAX['bpm']} bpm tensão {CLIMAX['tensao_txt']}, "
          f"trilha {TOTAL}, leitmotif {MOTIVO}")


if __name__ == "__main__":
    main()
