#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460): pista de testes vista
de cima, com cones, barreiras, rota A* (29 passos, 58 m) e o carro-sensor
percorrendo o traçado. Veículo simulado rotulado."""
import math
import os
from collections import deque

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
W, H = 820, 460
SANS = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
SANS_R = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"

PISTA = [
    "....#.......#...",
    "....#.....C.#...",
    "..C.#.......#...",
    "....#...#...#...",
    "....#...#...#...",
    "S...#...#...#..G",
    "....#...#...#...",
    "......C.#.....C.",
    "......C.#.......",
    "........#.......",
]


def fonte(tam, negrito=True):
    return ImageFont.truetype(SANS if negrito else SANS_R, tam)


def caminho():
    inicio = meta = None
    for y, linha in enumerate(PISTA):
        for x, c in enumerate(linha):
            if c == "S":
                inicio = (x, y)
            if c == "G":
                meta = (x, y)
    fila = deque([inicio])
    pai = {inicio: None}
    while fila:
        x, y = fila.popleft()
        if (x, y) == meta:
            break
        for dx, dy in ((1, 0), (0, 1), (-1, 0), (0, -1)):
            v = (x + dx, y + dy)
            if 0 <= v[0] < 16 and 0 <= v[1] < 10 and v not in pai \
                    and PISTA[v[1]][v[0]] in ".SG":
                pai[v] = (x, y)
                fila.append(v)
    rota, atual = [], meta
    while atual is not None:
        rota.append(atual)
        atual = pai[atual]
    return rota[::-1]


ROTA = caminho()
CEL = 30
X0, Y0 = 170, 104


def centro(celula):
    x, y = celula
    return (X0 + x * CEL + CEL // 2, Y0 + y * CEL + CEL // 2)


def cena(quadro=0, total=12):
    img = Image.new("RGB", (W, H), (29, 33, 38))
    d = ImageDraw.Draw(img)
    d.rectangle([30, 24, W - 30, H - 24], fill=(44, 48, 54), outline=(69, 75, 82), width=3)
    d.text((54, 40), "ARA 923 · Transporte Autônomo", font=fonte(27), fill=(238, 240, 230))
    d.text((54, 76), "pista de testes vista de cima — veículo simulado, grade de ocupação",
           font=fonte(15, False), fill=(185, 190, 176))
    d.rectangle([W - 232, 40, W - 54, 70], fill=(224, 123, 42))
    d.text((W - 216, 47), "VEÍCULO SIMULADO", font=fonte(14), fill=(43, 22, 4))
    # asfalto com grade
    d.rectangle([X0 - 8, Y0 - 8, X0 + 16 * CEL + 8, Y0 + 10 * CEL + 8],
                fill=(51, 56, 63), outline=(242, 193, 78), width=3)
    for x in range(17):
        d.line([(X0 + x * CEL, Y0), (X0 + x * CEL, Y0 + 10 * CEL)], fill=(72, 78, 86))
    for y in range(11):
        d.line([(X0, Y0 + y * CEL), (X0 + 16 * CEL, Y0 + y * CEL)], fill=(72, 78, 86))
    for y, linha in enumerate(PISTA):
        for x, c in enumerate(linha):
            px, py = X0 + x * CEL, Y0 + y * CEL
            if c == "#":
                d.rectangle([px + 2, py + 2, px + CEL - 2, py + CEL - 2],
                            fill=(69, 75, 82), outline=(28, 32, 38), width=2)
            elif c == "C":
                d.polygon([(px + CEL // 2, py + 6), (px + 8, py + CEL - 6),
                           (px + CEL - 8, py + CEL - 6)],
                          fill=(224, 123, 42), outline=(156, 79, 20))
                d.rectangle([px + 14, py + CEL // 2, px + CEL - 14, py + CEL // 2 + 6],
                            fill=(246, 240, 221))
    pontos = [centro(c) for c in ROTA]
    for (x1, y1), (x2, y2) in zip(pontos, pontos[1:]):
        passos = max(int(math.hypot(x2 - x1, y2 - y1) // 12), 1)
        for i in range(passos + 1):
            t = i / passos
            cx, cy = x1 + (x2 - x1) * t, y1 + (y2 - y1) * t
            d.ellipse([cx - 4, cy - 4, cx + 4, cy + 4], fill=(242, 193, 78))
    gx, gy = pontos[-1]
    d.ellipse([gx - 14, gy - 14, gx + 14, gy + 14], fill=(177, 58, 42),
              outline=(246, 240, 221), width=3)
    # carro-sensor avançando pela rota
    idx = round((len(pontos) - 1) * quadro / (total - 1))
    cx, cy = pontos[idx]
    for raio in (34, 52):
        d.arc([cx - raio, cy - raio, cx + raio, cy + raio], -55, 55,
              fill=(127, 212, 193), width=3)
    d.rounded_rectangle([cx - 24, cy - 14, cx + 24, cy + 14], radius=8,
                        fill=(127, 212, 193), outline=(23, 63, 58), width=3)
    d.rounded_rectangle([cx - 6, cy - 10, cx + 12, cy + 10], radius=4, fill=(23, 63, 58))
    d.ellipse([cx + 17, cy - 4, cx + 25, cy + 4], fill=(177, 58, 42))
    d.text((54, H - 40), "rota A*: 29 passos · 58 m · parada a 50 km/h: 28,4 m → 20 m: FREAR",
           font=fonte(15), fill=(242, 193, 78))
    return img


def main():
    assert len(ROTA) - 1 == 29, len(ROTA) - 1
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    quadros = [cena(i) for i in range(12)]
    quadros[5].save(os.path.join(RAIZ, "assets", "print.png"))
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=180, loop=0)
    print("assets/print.png e assets/demo.gif gerados (820x460)")


if __name__ == "__main__":
    main()
