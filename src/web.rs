//! UI-objeto do ARA 923: pista de testes vista de cima — asfalto escuro,
//! faixas pintadas, cones laranja, barreiras e o carro-sensor com arcos de
//! percepção sobre a grade. Sem CDN, sem fonte externa.

use crate::nucleo::{demo, fmt};

pub fn pagina_html() -> String {
    let d = demo();
    let cel = 44usize;
    let (largura, altura) = (d.grade.largura * cel, d.grade.altura * cel);
    let mut pecas = String::new();
    for y in 0..d.grade.altura {
        for x in 0..d.grade.largura {
            let (px, py) = (x * cel, y * cel);
            match d.grade.celula(x, y) {
                '#' => pecas.push_str(&format!(
                    "<rect x=\"{px}\" y=\"{py}\" width=\"{cel}\" height=\"{cel}\" fill=\"#454b52\" stroke=\"#2c3036\" stroke-width=\"2\"/>"
                )),
                'C' => pecas.push_str(&format!(
                    "<g><polygon points=\"{},{} {},{} {},{}\" fill=\"#e07b2a\" stroke=\"#9c4f14\" stroke-width=\"2\"/>\
<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"6\" fill=\"#f6f0dd\"/></g>",
                    px + cel / 2, py + 6, px + 8, py + cel - 6, px + cel - 8, py + cel - 6,
                    px + 13, py + cel / 2, cel - 26
                )),
                _ => {}
            }
        }
    }
    let pontos: Vec<String> = d
        .caminho
        .iter()
        .map(|&(x, y)| format!("{},{}", x * cel + cel / 2, y * cel + cel / 2))
        .collect();
    let (sx, sy) = ((d.grade.inicio.0 * cel + cel / 2) as i64, (d.grade.inicio.1 * cel + cel / 2) as i64);
    let (gx, gy) = (d.grade.meta.0 * cel + cel / 2, d.grade.meta.1 * cel + cel / 2);
    let passos = d.caminho.len() - 1;
    format!(
        r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 923 — Transporte Autônomo</title>
<style>
  * {{ box-sizing: border-box; }}
  body {{ margin:0; font-family: "Trebuchet MS", Verdana, sans-serif; color:#eef0e6;
    background:#1d2126; padding:26px 16px 42px; }}
  .pista {{ max-width:980px; margin:0 auto; background:#2c3036; border:3px solid #454b52;
    box-shadow:0 20px 44px rgba(0,0,0,.55); padding:22px 26px 26px; }}
  .placa {{ float:right; background:#e07b2a; color:#2b1604; padding:5px 12px; font-weight:bold;
    letter-spacing:.12em; font-size:12.5px; text-transform:uppercase; }}
  h1 {{ margin:0; font-size:32px; letter-spacing:.01em; }}
  .sub {{ margin:5px 0 16px; color:#b9beb0; max-width:680px; line-height:1.45; }}
  .asfalto {{ background:
      repeating-linear-gradient(0deg, transparent 0 43px, rgba(238,240,230,.14) 43px 44px),
      repeating-linear-gradient(90deg, transparent 0 43px, rgba(238,240,230,.14) 43px 44px),
      #33383f;
    border:2px solid #f2c14e; padding:10px; }}
  svg {{ width:100%; height:auto; display:block; }}
  .rota {{ fill:none; stroke:#f2c14e; stroke-width:6; stroke-linecap:round; stroke-linejoin:round;
    stroke-dasharray:2 12; }}
  .arco {{ fill:none; stroke:#7fd4c1; stroke-width:3; opacity:.85; animation:pulsar 1.8s infinite; }}
  @keyframes pulsar {{ 0%,100% {{ opacity:.25; }} 50% {{ opacity:.95; }} }}
  .painel {{ display:flex; flex-wrap:wrap; gap:16px; align-items:end; margin:18px 0 4px; }}
  label {{ font-size:12.5px; text-transform:uppercase; letter-spacing:.1em; color:#b9beb0;
    display:grid; gap:5px; }}
  input {{ font:inherit; padding:7px 10px; width:150px; background:#1d2126; color:#eef0e6;
    border:1.5px solid #f2c14e; }}
  button {{ font:inherit; padding:9px 18px; background:#f2c14e; color:#2b2004; border:0;
    cursor:pointer; font-weight:bold; text-transform:uppercase; letter-spacing:.08em; }}
  button:hover {{ background:#e07b2a; }}
  #resultado {{ font-size:18px; min-height:28px; margin:12px 0 0; }}
  #resultado b {{ padding:2px 10px; border-radius:3px; color:#14161a; }}
  .nota {{ color:#9aa08f; font-size:13.5px; margin-top:14px; line-height:1.5; }}
</style>
</head>
<body>
<div class="pista">
  <div class="placa">veículo simulado</div>
  <h1>ARA 923 · Transporte Autônomo</h1>
  <p class="sub">Pista de testes vista de cima: grade de ocupação com barreiras e cones,
  rota planejada por <b>A*</b> ({passos} passos, {metros} m) e regras de decisão explícitas
  a partir da distância de frenagem. Simulação rotulada — nenhum carro de verdade.</p>
  <div class="asfalto">
  <svg viewBox="0 0 {largura} {altura}" role="img" aria-label="Pista de testes com cones, barreiras, rota A* e carro-sensor">
    {pecas}
    <polyline class="rota" points="{pontos}"/>
    <circle cx="{gx}" cy="{gy}" r="15" fill="#b13a2a" stroke="#f6f0dd" stroke-width="3"/>
    <g id="carro">
      <path class="arco" d="M {sx1} {sy1} A 58 58 0 0 1 {sx1} {sy2}"/>
      <path class="arco" style="animation-delay:.6s" d="M {sx2} {sy3} A 92 92 0 0 1 {sx2} {sy4}"/>
      <rect x="{carx}" y="{cary}" width="52" height="30" rx="9" fill="#7fd4c1" stroke="#173f3a" stroke-width="3"/>
      <rect x="{vidrox}" y="{cary2}" width="20" height="22" rx="5" fill="#173f3a"/>
      <circle cx="{sensorx}" cy="{sy}" r="5" fill="#b13a2a"/>
    </g>
  </svg>
  </div>
  <div class="painel">
    <label>Velocidade (km/h) <input id="velocidade" type="number" value="50" min="0" max="200"></label>
    <label>Obstáculo a (m) <input id="distancia" type="number" value="20" min="0" max="500"></label>
    <button id="decidir" type="button">Decidir</button>
  </div>
  <p id="resultado">Demo a 50 km/h: obstáculo a 20 m → <b style="background:#e05252">FREAR</b>
  (parada em 28,4 m) · a 40 m → REDUZIR · a 80 m → SEGUIR.</p>
  <p class="nota">Premissas declaradas: reação de 0,5 s, desaceleração de 4,5 m/s², célula de 2 m.
  Regra: dentro da parada +10% freia; dentro do dobro reduz; além segue. Tudo em 127.0.0.1:9230.</p>
</div>
<script>
  const cores = {{ FREAR: "#e05252", REDUZIR: "#f2c14e", SEGUIR: "#7fd48a" }};
  async function decidir() {{
    const corpo = {{ velocidade_kmh: Number(document.getElementById("velocidade").value),
      distancia_m: Number(document.getElementById("distancia").value) }};
    const r = await fetch("/api/decisao", {{ method: "POST",
      headers: {{"Content-Type": "application/json"}}, body: JSON.stringify(corpo) }});
    const dados = await r.json();
    const saida = document.getElementById("resultado");
    if (!r.ok) {{ saida.textContent = "Erro: " + (dados.erro || r.status); return; }}
    const n = (v) => v.toFixed(1).replace(".", ",");
    saida.innerHTML = "A " + corpo.velocidade_kmh + " km/h, obstáculo a " + corpo.distancia_m +
      " m → <b style=\"background:" + cores[dados.decisao] + "\">" + dados.decisao + "</b>" +
      " · distância de parada " + n(dados.distancia_parada_m) + " m" +
      " · velocidade segura p/ essa distância: " + n(dados.velocidade_segura_kmh) + " km/h";
  }}
  document.getElementById("decidir").addEventListener("click", decidir);
</script>
</body>
</html>
"##,
        passos = passos,
        metros = fmt(passos as f64 * crate::nucleo::CELULA_M, 0),
        largura = largura,
        altura = altura,
        pecas = pecas,
        pontos = pontos.join(" "),
        gx = gx,
        gy = gy,
        sy = sy,
        sx1 = sx + 34,
        sy1 = sy - 40,
        sy2 = sy + 40,
        sx2 = sx + 52,
        sy3 = sy - 64,
        sy4 = sy + 64,
        carx = sx - 26,
        cary = sy - 15,
        vidrox = sx - 8,
        cary2 = sy - 11,
        sensorx = sx + 24,
    )
}
