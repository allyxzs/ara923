//! Núcleo do ARA 923: grade de ocupação, planejamento A*, distância de
//! frenagem e regras de decisão explícitas. Veículo SIMULADO e rotulado:
//! nada aqui percebe o mundo real nem dirige de verdade.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

/// Pista de testes de exemplo (igual a `exemplo/pista.txt`).
/// `#` = barreira, `C` = cone, `S` = partida, `G` = chegada, `.` = livre.
/// Cada célula representa 2 m × 2 m no modelo declarado.
pub const PISTA_EXEMPLO: &str = "\
....#.......#...
....#.....C.#...
..C.#.......#...
....#...#...#...
....#...#...#...
S...#...#...#..G
....#...#...#...
......C.#.....C.
......C.#.......
........#.......
";

pub const CELULA_M: f64 = 2.0;
/// Premissas declaradas do modelo de frenagem.
pub const REACAO_S: f64 = 0.5;
pub const DESACELERACAO_MS2: f64 = 4.5;

#[derive(Debug, Clone, PartialEq)]
pub struct Grade {
    pub largura: usize,
    pub altura: usize,
    pub celulas: Vec<char>,
    pub inicio: (usize, usize),
    pub meta: (usize, usize),
}

impl Grade {
    pub fn celula(&self, x: usize, y: usize) -> char {
        self.celulas[y * self.largura + x]
    }
    pub fn livre(&self, x: usize, y: usize) -> bool {
        matches!(self.celula(x, y), '.' | 'S' | 'G')
    }
    pub fn obstaculos(&self) -> usize {
        self.celulas.iter().filter(|c| **c == '#').count()
    }
    pub fn cones(&self) -> usize {
        self.celulas.iter().filter(|c| **c == 'C').count()
    }
}

pub fn analisar_grade(texto: &str) -> Result<Grade, String> {
    let linhas: Vec<&str> = texto.lines().map(|l| l.trim_end()).filter(|l| !l.is_empty()).collect();
    if linhas.is_empty() {
        return Err("grade vazia".to_string());
    }
    let largura = linhas[0].chars().count();
    let mut celulas = Vec::new();
    let (mut inicio, mut meta) = (None, None);
    for (y, linha) in linhas.iter().enumerate() {
        if linha.chars().count() != largura {
            return Err(format!("linha {} com largura diferente de {largura}", y + 1));
        }
        for (x, c) in linha.chars().enumerate() {
            match c {
                '.' | '#' | 'C' => {}
                'S' => inicio = Some((x, y)),
                'G' => meta = Some((x, y)),
                outro => return Err(format!("caractere inválido '{outro}' em ({x},{y})")),
            }
            celulas.push(c);
        }
    }
    Ok(Grade {
        largura,
        altura: linhas.len(),
        celulas,
        inicio: inicio.ok_or("grade sem partida 'S'")?,
        meta: meta.ok_or("grade sem chegada 'G'")?,
    })
}

#[derive(Eq, PartialEq)]
struct NoAberto {
    f: usize,
    pos: (usize, usize),
}
impl Ord for NoAberto {
    fn cmp(&self, outro: &Self) -> Ordering {
        outro.f.cmp(&self.f) // BinaryHeap é max-heap: invertemos p/ menor f
    }
}
impl PartialOrd for NoAberto {
    fn partial_cmp(&self, outro: &Self) -> Option<Ordering> {
        Some(self.cmp(outro))
    }
}

/// A* em 4 direções, custo 1 por célula, heurística de Manhattan.
pub fn astar(grade: &Grade) -> Option<Vec<(usize, usize)>> {
    let h = |p: (usize, usize)| p.0.abs_diff(grade.meta.0) + p.1.abs_diff(grade.meta.1);
    let mut g: HashMap<(usize, usize), usize> = HashMap::new();
    let mut pai: HashMap<(usize, usize), (usize, usize)> = HashMap::new();
    let mut abertos = BinaryHeap::new();
    g.insert(grade.inicio, 0);
    abertos.push(NoAberto { f: h(grade.inicio), pos: grade.inicio });
    while let Some(NoAberto { pos, .. }) = abertos.pop() {
        if pos == grade.meta {
            let mut caminho = vec![pos];
            let mut atual = pos;
            while let Some(&p) = pai.get(&atual) {
                caminho.push(p);
                atual = p;
            }
            caminho.reverse();
            return Some(caminho);
        }
        let custo = g[&pos];
        let vizinhos = [
            (pos.0.wrapping_sub(1), pos.1),
            (pos.0 + 1, pos.1),
            (pos.0, pos.1.wrapping_sub(1)),
            (pos.0, pos.1 + 1),
        ];
        for v in vizinhos {
            if v.0 >= grade.largura || v.1 >= grade.altura || !grade.livre(v.0, v.1) {
                continue;
            }
            if custo + 1 < *g.get(&v).unwrap_or(&usize::MAX) {
                g.insert(v, custo + 1);
                pai.insert(v, pos);
                abertos.push(NoAberto { f: custo + 1 + h(v), pos: v });
            }
        }
    }
    None
}

/// Distância total de parada: reação + frenagem (v em km/h).
pub fn distancia_frenagem_m(velocidade_kmh: f64, reacao_s: f64, desaceleracao_ms2: f64) -> f64 {
    let v = velocidade_kmh / 3.6;
    v * reacao_s + v * v / (2.0 * desaceleracao_ms2)
}

/// Maior velocidade (km/h) cuja distância de parada cabe em `distancia_m`.
pub fn velocidade_segura_kmh(distancia_m: f64, reacao_s: f64, desaceleracao_ms2: f64) -> f64 {
    // resolve v*t + v²/(2a) = d  ->  v = -a*t + sqrt(a²t² + 2a*d)
    let a = desaceleracao_ms2;
    let v = -a * reacao_s + (a * a * reacao_s * reacao_s + 2.0 * a * distancia_m.max(0.0)).sqrt();
    v * 3.6
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decisao {
    Frear,
    Reduzir,
    Seguir,
}

impl Decisao {
    pub fn nome(&self) -> &'static str {
        match self {
            Decisao::Frear => "FREAR",
            Decisao::Reduzir => "REDUZIR",
            Decisao::Seguir => "SEGUIR",
        }
    }
}

/// Regra explícita: obstáculo dentro da distância de parada (+ margem de
/// 10%) => FREAR; dentro do dobro => REDUZIR; além => SEGUIR.
pub fn decidir(velocidade_kmh: f64, distancia_obstaculo_m: f64) -> (Decisao, f64) {
    let parada = distancia_frenagem_m(velocidade_kmh, REACAO_S, DESACELERACAO_MS2);
    let decisao = if distancia_obstaculo_m <= parada * 1.1 {
        Decisao::Frear
    } else if distancia_obstaculo_m <= parada * 2.0 {
        Decisao::Reduzir
    } else {
        Decisao::Seguir
    };
    (decisao, parada)
}

pub fn fmt(n: f64, casas: usize) -> String {
    format!("{:.*}", casas, n).replace('.', ",")
}

pub struct Demo {
    pub grade: Grade,
    pub caminho: Vec<(usize, usize)>,
    pub frenagens: Vec<(f64, f64)>, // (km/h, metros)
    pub decisoes: Vec<(f64, f64, Decisao, f64)>, // (km/h, distância, decisão, parada)
}

pub fn demo() -> Demo {
    let grade = analisar_grade(PISTA_EXEMPLO).expect("pista de exemplo válida");
    let caminho = astar(&grade).expect("pista de exemplo tem caminho");
    Demo {
        grade,
        caminho,
        frenagens: [30.0, 50.0, 80.0]
            .iter()
            .map(|&v| (v, distancia_frenagem_m(v, REACAO_S, DESACELERACAO_MS2)))
            .collect(),
        decisoes: [(50.0, 20.0), (50.0, 40.0), (50.0, 80.0)]
            .iter()
            .map(|&(v, d)| {
                let (decisao, parada) = decidir(v, d);
                (v, d, decisao, parada)
            })
            .collect(),
    }
}

pub fn texto_demo() -> String {
    let d = demo();
    let passos = d.caminho.len() - 1;
    let mut s = String::new();
    s.push_str("ARA 923 — Transporte Autônomo (demo determinística, pista de testes simulada)\n");
    s.push_str("Veículo simulado rotulado: grade de ocupação de brinquedo, sem dirigir de verdade.\n\n");
    s.push_str(&format!(
        "Grade de ocupação: {}x{} células de {} m · {} barreiras · {} cones\n",
        d.grade.largura,
        d.grade.altura,
        fmt(CELULA_M, 0),
        d.grade.obstaculos(),
        d.grade.cones()
    ));
    s.push_str(&format!(
        "Rota A* partida → chegada: {} passos · {} m de percurso\n",
        passos,
        fmt(passos as f64 * CELULA_M, 0)
    ));
    s.push_str(&format!(
        "\nDistância de parada (reação {} s + desaceleração {} m/s², premissas declaradas):\n",
        fmt(REACAO_S, 1),
        fmt(DESACELERACAO_MS2, 1)
    ));
    for (v, m) in &d.frenagens {
        s.push_str(&format!("  {} km/h → {} m\n", fmt(*v, 0), fmt(*m, 1)));
    }
    s.push_str("\nRegras de decisão a 50 km/h (parada em 28,4 m):\n");
    for (_, dist, decisao, _) in &d.decisoes {
        s.push_str(&format!(
            "  obstáculo a {} m → {}\n",
            fmt(*dist, 0),
            decisao.nome()
        ));
    }
    s
}

pub fn texto_rota(grade: &Grade) -> Result<String, String> {
    let caminho = astar(grade).ok_or("sem caminho livre entre S e G nesta grade")?;
    let mut marcadas: Vec<Vec<char>> = (0..grade.altura)
        .map(|y| (0..grade.largura).map(|x| grade.celula(x, y)).collect())
        .collect();
    for &(x, y) in &caminho {
        if marcadas[y][x] == '.' {
            marcadas[y][x] = '*';
        }
    }
    let mut s = String::new();
    for linha in marcadas {
        s.extend(linha);
        s.push('\n');
    }
    let passos = caminho.len() - 1;
    s.push_str(&format!(
        "A*: {} passos · {} m (célula de {} m) · {} barreiras e {} cones evitados\n",
        passos,
        fmt(passos as f64 * CELULA_M, 0),
        fmt(CELULA_M, 0),
        grade.obstaculos(),
        grade.cones()
    ));
    Ok(s)
}
