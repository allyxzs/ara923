//! Gráfico SVG determinístico gerado pelo próprio código: a grade de
//! ocupação da pista de exemplo com o caminho A* marcado.

use crate::nucleo::{demo, fmt, CELULA_M};

pub fn grafico_svg() -> String {
    let d = demo();
    let (w, h) = (820, 460);
    let cel = 38usize;
    let (x0, y0) = (90usize, 76usize);
    let no_caminho: Vec<(usize, usize)> = d.caminho.clone();
    let mut celulas = String::new();
    for y in 0..d.grade.altura {
        for x in 0..d.grade.largura {
            let c = d.grade.celula(x, y);
            let cor = match c {
                '#' => "#3a3f44",
                'C' => "#e07b2a",
                'S' => "#3f9e4d",
                'G' => "#b13a2a",
                _ if no_caminho.contains(&(x, y)) => "#f2c14e",
                _ => "#e8e4d8",
            };
            celulas.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\" stroke=\"#c9c2ae\"/>\n  ",
                x0 + x * cel,
                y0 + y * cel,
                cel - 2,
                cel - 2,
                cor
            ));
        }
    }
    let passos = d.caminho.len() - 1;
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">\n  \
<rect width=\"{w}\" height=\"{h}\" fill=\"#f4f1e6\"/>\n  \
<text x=\"40\" y=\"40\" font-family=\"Georgia, serif\" font-size=\"24\" fill=\"#23272b\">Grade de ocupação e rota A* — pista de testes</text>\n  \
<text x=\"40\" y=\"62\" font-family=\"Georgia, serif\" font-size=\"14\" fill=\"#6b6250\">ARA 923 Transporte Autônomo · veículo simulado rotulado, célula de {} m</text>\n  \
{celulas}\
<text x=\"40\" y=\"{}\" font-family=\"Georgia, serif\" font-size=\"13\" fill=\"#6b6250\">Verde = partida · vermelho = chegada · amarelo = caminho ({} passos, {} m) · cinza = barreira · laranja = cone</text>\n</svg>\n",
        fmt(CELULA_M, 0),
        h - 14,
        passos,
        fmt(passos as f64 * CELULA_M, 0)
    )
}
