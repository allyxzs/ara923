use ara923::grafico::grafico_svg;
use ara923::nucleo::{
    analisar_grade, astar, decidir, demo, distancia_frenagem_m, velocidade_segura_kmh, Decisao,
    PISTA_EXEMPLO,
};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

#[test]
fn astar_encontra_rota_otima_na_pista() {
    let d = demo();
    assert_eq!(d.caminho.len() - 1, 29);
    assert_eq!(d.caminho.first(), Some(&(0, 5)));
    assert_eq!(d.caminho.last(), Some(&(15, 5)));
    // nenhum passo atravessa barreira/cone e passos são adjacentes
    for par in d.caminho.windows(2) {
        assert_eq!(par[0].0.abs_diff(par[1].0) + par[0].1.abs_diff(par[1].1), 1);
        assert!(d.grade.livre(par[1].0, par[1].1));
    }
    assert_eq!(d.grade.obstaculos(), 21);
    assert_eq!(d.grade.cones(), 5);
}

#[test]
fn exemplo_pista_igual_ao_embutido() {
    let arquivo = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/exemplo/pista.txt"))
        .expect("exemplo/pista.txt existe");
    assert_eq!(arquivo, PISTA_EXEMPLO);
}

#[test]
fn grade_sem_caminho_e_grade_invalida() {
    let fechada = analisar_grade("S#G\n###\n").unwrap();
    assert!(astar(&fechada).is_none());
    assert!(analisar_grade("S?G\n").is_err());
    assert!(analisar_grade("...\n").is_err());
}

#[test]
fn frenagem_bate_com_a_fisica_declarada() {
    // 50 km/h: 13,889 m/s -> 6,94 m de reação + 21,43 m de frenagem
    assert!((distancia_frenagem_m(50.0, 0.5, 4.5) - 28.37).abs() < 0.01);
    assert!((distancia_frenagem_m(30.0, 0.5, 4.5) - 11.89).abs() < 0.01);
    assert!((distancia_frenagem_m(80.0, 0.5, 4.5) - 65.98).abs() < 0.01);
    // velocidade segura é a inversa da distância de parada
    let v = velocidade_segura_kmh(20.0, 0.5, 4.5);
    assert!((v - 40.9).abs() < 0.1);
    assert!((distancia_frenagem_m(v, 0.5, 4.5) - 20.0).abs() < 0.01);
}

#[test]
fn regras_de_decisao() {
    assert_eq!(decidir(50.0, 20.0).0, Decisao::Frear);
    assert_eq!(decidir(50.0, 40.0).0, Decisao::Reduzir);
    assert_eq!(decidir(50.0, 80.0).0, Decisao::Seguir);
    assert_eq!(decidir(0.0, 1.0).0, Decisao::Seguir);
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("29 passos, 58 m"));
}

#[test]
fn servidor_health_e_decisao() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            if let Ok(stream) = stream {
                ara923::servidor::atender(stream);
            }
        }
    });
    let pedir = |requisicao: &str| -> String {
        let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
        s.write_all(requisicao.as_bytes()).unwrap();
        let mut resposta = String::new();
        s.read_to_string(&mut resposta).unwrap();
        resposta
    };
    let health = pedir("GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(health.contains("\"agente\":\"ara923\""), "{health}");
    assert!(health.contains("\"porta\":9230"));
    let pagina = pedir("GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(pagina.contains("veículo simulado"));
    let corpo = "{\"velocidade_kmh\":50,\"distancia_m\":20}";
    let decisao = pedir(&format!(
        "POST /api/decisao HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{corpo}",
        corpo.len()
    ));
    assert!(decisao.contains("\"decisao\":\"FREAR\""), "{decisao}");
}
