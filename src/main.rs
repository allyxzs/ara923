//! CLI do ARA 923 — Transporte Autônomo (simulado, local, só stdlib).

use ara923::grafico::grafico_svg;
use ara923::nucleo::{
    analisar_grade, decidir, distancia_frenagem_m, fmt, texto_demo, texto_rota,
    velocidade_segura_kmh, DESACELERACAO_MS2, PISTA_EXEMPLO, REACAO_S,
};
use ara923::servidor::servir;
use ara923::VERSAO;

const AJUDA: &str = "ARA 923 — Transporte Autônomo 1.0.0
Veículos que percebem, decidem e dirigem — em simulação rotulada, local e privado.

Uso:
  ara923 demo                          demonstração determinística (offline)
  ara923 rota [pista.txt]              A* na grade de ocupação (padrão: exemplo)
  ara923 frenagem --velocidade 50      distância de parada (km/h)
  ara923 decisao --velocidade 50 --distancia 20
                                       FREAR/REDUZIR/SEGUIR pelas regras explícitas
  ara923 grafico [arquivo.svg]         grade + caminho em SVG (padrão: stdout)
  ara923 serve                         interface web em http://127.0.0.1:9230/
  ara923 --version | --help

Premissas declaradas: reação 0,5 s · desaceleração 4,5 m/s² · célula de 2 m.
";

fn valor_flag(args: &[String], flag: &str) -> Option<f64> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .and_then(|v| v.parse().ok())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let codigo = executar(&args);
    std::process::exit(codigo);
}

fn executar(args: &[String]) -> i32 {
    match args.first().map(|s| s.as_str()) {
        None | Some("--help") | Some("-h") | Some("help") => {
            print!("{AJUDA}");
            0
        }
        Some("--version") | Some("-V") => {
            println!("ara923 {VERSAO}");
            0
        }
        Some("demo") => {
            print!("{}", texto_demo());
            0
        }
        Some("rota") => {
            let texto = match args.get(1) {
                Some(arquivo) => match std::fs::read_to_string(arquivo) {
                    Ok(t) => t,
                    Err(e) => {
                        eprintln!("erro: não consegui ler {arquivo}: {e}");
                        return 1;
                    }
                },
                None => PISTA_EXEMPLO.to_string(),
            };
            match analisar_grade(&texto).and_then(|g| texto_rota(&g)) {
                Ok(s) => {
                    print!("{s}");
                    0
                }
                Err(e) => {
                    eprintln!("erro: {e}");
                    1
                }
            }
        }
        Some("frenagem") => match valor_flag(args, "--velocidade") {
            Some(v) if v >= 0.0 => {
                let m = distancia_frenagem_m(v, REACAO_S, DESACELERACAO_MS2);
                println!(
                    "A {} km/h: parada em {} m (reação {} s + desaceleração {} m/s²)",
                    fmt(v, 0),
                    fmt(m, 1),
                    fmt(REACAO_S, 1),
                    fmt(DESACELERACAO_MS2, 1)
                );
                0
            }
            _ => {
                eprintln!("uso: ara923 frenagem --velocidade <km/h>");
                2
            }
        },
        Some("decisao") => {
            match (valor_flag(args, "--velocidade"), valor_flag(args, "--distancia")) {
                (Some(v), Some(d)) if v >= 0.0 && d >= 0.0 => {
                    let (decisao, parada) = decidir(v, d);
                    println!(
                        "A {} km/h com obstáculo a {} m: {} (parada em {} m; velocidade segura p/ essa distância: {} km/h)",
                        fmt(v, 0),
                        fmt(d, 0),
                        decisao.nome(),
                        fmt(parada, 1),
                        fmt(velocidade_segura_kmh(d, REACAO_S, DESACELERACAO_MS2), 1)
                    );
                    0
                }
                _ => {
                    eprintln!("uso: ara923 decisao --velocidade <km/h> --distancia <m>");
                    2
                }
            }
        }
        Some("grafico") => {
            let svg = grafico_svg();
            match args.get(1) {
                Some(arquivo) => match std::fs::write(arquivo, svg) {
                    Ok(()) => {
                        println!("gráfico escrito em {arquivo}");
                        0
                    }
                    Err(e) => {
                        eprintln!("erro: {e}");
                        1
                    }
                },
                None => {
                    print!("{svg}");
                    0
                }
            }
        }
        Some("serve") => match servir() {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("erro ao servir: {e}");
                1
            }
        },
        Some(outro) => {
            eprintln!("comando desconhecido: {outro}\n\n{AJUDA}");
            2
        }
    }
}
