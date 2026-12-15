//! Servidor local do ARA 923 — só 127.0.0.1:9230, stdlib (TcpListener).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::nucleo::{decidir, demo, velocidade_segura_kmh, DESACELERACAO_MS2, REACAO_S};
use crate::web::pagina_html;
use crate::PORTA;

fn responder(stream: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

/// Extrai um número de um JSON simples `{"chave": 123.4}` (sem crates).
fn numero_json(corpo: &str, chave: &str) -> Option<f64> {
    let pos = corpo.find(&format!("\"{chave}\""))?;
    let resto = &corpo[pos + chave.len() + 2..];
    let resto = resto.trim_start().strip_prefix(':')?.trim_start();
    let fim = resto
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | 'e' | 'E' | '+')))
        .unwrap_or(resto.len());
    resto[..fim].parse().ok()
}

pub fn atender(mut stream: TcpStream) {
    let mut buf = [0u8; 8192];
    let lidos = stream.read(&mut buf).unwrap_or(0);
    let requisicao = String::from_utf8_lossy(&buf[..lidos]).to_string();
    let mut partes = requisicao.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let caminho = partes.next().unwrap_or("/");
    let corpo = requisicao.split("\r\n\r\n").nth(1).unwrap_or("");
    match (metodo, caminho) {
        ("GET", "/") => responder(&mut stream, "200 OK", "text/html", &pagina_html()),
        ("GET", "/api/health") => responder(
            &mut stream,
            "200 OK",
            "application/json",
            &format!(
                "{{\"ok\":true,\"agente\":\"ara923\",\"nome\":\"Transporte Autônomo\",\"porta\":{PORTA}}}"
            ),
        ),
        ("GET", "/api/demo") => {
            let d = demo();
            let caminho_json: Vec<String> = d
                .caminho
                .iter()
                .map(|(x, y)| format!("[{x},{y}]"))
                .collect();
            responder(
                &mut stream,
                "200 OK",
                "application/json",
                &format!(
                    "{{\"nota\":\"veículo simulado rotulado\",\"passos\":{},\"caminho\":[{}],\"barreiras\":{},\"cones\":{}}}",
                    d.caminho.len() - 1,
                    caminho_json.join(","),
                    d.grade.obstaculos(),
                    d.grade.cones()
                ),
            );
        }
        ("POST", "/api/decisao") => {
            let velocidade = numero_json(corpo, "velocidade_kmh");
            let distancia = numero_json(corpo, "distancia_m");
            match (velocidade, distancia) {
                (Some(v), Some(dist)) if v >= 0.0 && dist >= 0.0 => {
                    let (decisao, parada) = decidir(v, dist);
                    let segura = velocidade_segura_kmh(dist, REACAO_S, DESACELERACAO_MS2);
                    responder(
                        &mut stream,
                        "200 OK",
                        "application/json",
                        &format!(
                            "{{\"decisao\":\"{}\",\"distancia_parada_m\":{parada:.4},\"velocidade_segura_kmh\":{segura:.4}}}",
                            decisao.nome()
                        ),
                    );
                }
                _ => responder(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    "{\"erro\":\"informe velocidade_kmh e distancia_m não negativos\"}",
                ),
            }
        }
        _ => responder(
            &mut stream,
            "404 Not Found",
            "application/json",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

pub fn servir() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 923 Transporte Autônomo em http://127.0.0.1:{PORTA}/ (só localhost)");
    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            std::thread::spawn(move || atender(stream));
        }
    }
    Ok(())
}
