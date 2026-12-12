//! Contract tests for the versioned JSON API (issue #28) plus
//! characterization tests for the domain logic absorbed from lirica
//! (morphology resolver, caesuras, popular forms).

#![cfg(feature = "serde")]
use joaju_lirica::contract::{analisar, analisar_entrada, analisar_json, AnaliseConfig};
use joaju_lirica::{AnaliseInput, OverrideVerso};

const CAMOES: &str = "Amor é fogo que arde sem se ver,\n\
É ferida que dói e não se sente;\n\
É um contentamento descontente,\n\
É dor que desatina sem doer.\n\
\n\
É um não querer mais que bem querer;\n\
É um andar solitário entre a gente;\n\
É nunca contentar-se de contente;\n\
É um cuidar que ganha em se perder.\n\
\n\
É querer estar preso por vontade;\n\
É servir a quem vence, o vencedor;\n\
É ter com quem nos mata, lealdade.\n\
\n\
Mas como causar pode seu favor\n\
Nos corações humanos amizade,\n\
Se tão contrário a si é o mesmo Amor?";

const LEANDRO: &str = "Na cidade de Macaé\n\
Antigamente existia\n\
Um duque velho invejoso\n\
Que nada o satisfazia\n\
Desejava possuir\n\
Todo objeto que via.";

fn golden(nome: &str, analise: &joaju_lirica::Analise) -> String {
    let mut valor = serde_json::to_value(analise).unwrap();
    // Engine version changes every release; it is provenance, not schema.
    valor["engine_version"] = serde_json::Value::String("<engine_version>".to_string());
    let texto = serde_json::to_string_pretty(&valor).unwrap() + "\n";
    let caminho = format!("tests/fixtures/contract/{nome}.json");
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::create_dir_all("tests/fixtures/contract").unwrap();
        std::fs::write(&caminho, &texto).unwrap();
    }
    texto
}

fn assert_golden(nome: &str, analise: &joaju_lirica::Analise) {
    let obtido = golden(nome, analise);
    let esperado = std::fs::read_to_string(format!("tests/fixtures/contract/{nome}.json"))
        .unwrap_or_else(|_| panic!("golden fixture {nome} missing; run with UPDATE_GOLDEN=1"));
    assert_eq!(
        obtido, esperado,
        "contract output drifted from golden fixture {nome}; \
         if the change is intended, regenerate with UPDATE_GOLDEN=1 and review the diff"
    );
}

#[test]
fn golden_camoes_soneto() {
    let analise = analisar(CAMOES, &AnaliseConfig::default()).unwrap();
    assert_eq!(analise.schema_version, "1.2");
    assert_eq!(analise.versos.len(), 14);
    assert_eq!(analise.estrofes.len(), 4);
    assert_eq!(analise.forma.as_ref().unwrap().codigo, "soneto_italiano");
    assert!(analise
        .versos
        .iter()
        .all(|v| v.metro.as_ref().unwrap().codigo != "decassilabo_martelo"));
    assert_golden("camoes_amor_e_fogo", &analise);
}

#[test]
fn golden_leandro_popular() {
    let analise = analisar(LEANDRO, &AnaliseConfig::default()).unwrap();
    assert_eq!(analise.versos.len(), 6);
    assert_golden("leandro_cavalo_sextilha", &analise);
}

#[test]
fn golden_override_manual() {
    let input = AnaliseInput {
        texto: "Amor é fogo que arde sem se ver,".to_string(),
        titulo: Some("Amor é fogo que arde sem se ver".to_string()),
        autor: Some("Luís de Camões".to_string()),
        config: AnaliseConfig::default(),
        overrides: vec![OverrideVerso {
            verso: 1,
            tonicas: vec![3, 6, 10],
        }],
    };
    let analise = analisar_entrada(&input).unwrap();
    assert!(analise.versos[0].override_aplicado);
    assert_eq!(analise.versos[0].tonicas, vec![3, 6, 10]);
    assert_eq!(
        analise.versos[0].metro.as_ref().unwrap().codigo,
        "decassilabo_martelo"
    );
    assert_golden("override_manual", &analise);
}

#[test]
fn json_valido_estavel_e_com_proveniencia() {
    let entrada = serde_json::json!({
        "texto": CAMOES,
        "titulo": "Amor é fogo que arde sem se ver",
        "autor": "Luís de Camões",
        "config": { "elidir_pontuacao": true }
    })
    .to_string();
    let saida1 = analisar_json(&entrada);
    let saida2 = analisar_json(&entrada);
    assert_eq!(saida1, saida2, "field order/output must be deterministic");
    let valor: serde_json::Value = serde_json::from_str(&saida1).unwrap();
    assert_eq!(valor["schema_version"], "1.2");
    assert_eq!(valor["engine_version"], joaju_lirica::VERSION);
    assert_eq!(valor["config"]["elidir_pontuacao"], true);
    assert_eq!(valor["config"]["contagem_castilho"], true);
    // Spans slice the original verse.
    let verso = &valor["versos"][0];
    let original = verso["original"].as_str().unwrap();
    for silaba in verso["silabas"].as_array().unwrap() {
        let inicio = silaba["span"]["inicio"].as_u64().unwrap() as usize;
        let fim = silaba["span"]["fim"].as_u64().unwrap() as usize;
        assert!(original.get(inicio..fim).is_some(), "span fora do verso");
    }
}

#[test]
fn erros_estruturados() {
    let vazio: serde_json::Value = serde_json::from_str(&analisar_json("  \n\n")).unwrap();
    assert_eq!(vazio["erro"]["codigo"], "texto_vazio");

    let invalido: serde_json::Value = serde_json::from_str(&analisar_json("{oops")).unwrap();
    assert_eq!(invalido["erro"]["codigo"], "entrada_invalida");

    let fora = serde_json::json!({
        "texto": "Amor é fogo que arde sem se ver,",
        "overrides": [{ "verso": 9, "tonicas": [6, 10] }]
    })
    .to_string();
    let fora: serde_json::Value = serde_json::from_str(&analisar_json(&fora)).unwrap();
    assert_eq!(fora["erro"]["codigo"], "override_fora_do_intervalo");
}

#[test]
fn aviso_numero_ignorado() {
    let analise = analisar("Em 1500 o mar se abriu", &AnaliseConfig::default()).unwrap();
    assert_eq!(analise.avisos.len(), 1);
    assert_eq!(analise.avisos[0].codigo, "numero_ignorado");
    assert_eq!(analise.avisos[0].verso, Some(1));
}

// ---- Characterization of absorbed lirica logic ----

#[test]
fn resolver_lookback_ampliado() {
    use joaju_lirica::refinar_token_terminal;
    // R-DET: possessive determinant right before the token ("o meu canto";
    // "meu" is in the determinant class, as in the lirica original).
    let tok = refinar_token_terminal("Ouvi de longe o meu canto");
    assert_eq!(tok.regra.as_deref(), Some("R-DET"));
    // R-DET-MOD: determinant + nominal modifier + ambiguous noun.
    let tok = refinar_token_terminal("Ouvi de longe o doce canto");
    assert_eq!(tok.regra.as_deref(), Some("R-DET-MOD"));
    // R-PREP-CLITIC: preposition + clitic + infinitive ("para me amar";
    // "ver" is lexicon-resolved, so it never reaches the lookback).
    let tok = refinar_token_terminal("Nasci para me amar");
    assert_eq!(tok.regra.as_deref(), Some("R-PREP-CLITIC"));
    // R-ADV-MOD: intensity adverb + ambiguous adjective ("tão frio").
    let tok = refinar_token_terminal("O vento sopra tão frio");
    assert_eq!(tok.regra.as_deref(), Some("R-ADV-MOD"));
    // Enclisis detaches and resolves as verb.
    let tok = refinar_token_terminal("É nunca contentar-se de contente");
    assert!(!tok.tem_enclise);
}

#[test]
fn cesuras_camoes_caracterizacao() {
    let analise = analisar(CAMOES, &AnaliseConfig::default()).unwrap();
    // Captured from lirica's detectar_cesuras behavior.
    assert_eq!(analise.versos[0].cesuras, vec![5]);
    assert_eq!(analise.versos[1].cesuras, vec![6]);
}

#[test]
fn galope_confianca_derivada_nao_fixa() {
    // Corpus galope: refrain present, meter/scheme only partly canonical,
    // so derived confidence must be below the old invented 95 and the
    // observations must report the verified fractions.
    let texto = "Canto as glórias do mar e da terra,\n\
Canto as forças do céu e do vento,\n\
Neste verso de puro talento\n\
Que a rudeza da serra desterra.\n\
Minha lira na praia se aferra\n\
Ao clamor do bravio luar,\n\
Faço as pedras do abismo escutar\n\
O som da viola que chora,\n\
Na grandeza do mundo e da aurora,\n\
Nos galopes da beira do mar.";
    let analise = analisar(texto, &AnaliseConfig::default()).unwrap();
    let forma = analise.forma.expect("galope detectado");
    assert_eq!(forma.codigo, "galope_beira_mar");
    assert!(
        forma.confianca_percentual < 95,
        "confiança derivada não pode ser o 95 fixo: {}",
        forma.confianca_percentual
    );
    assert!(forma.observacoes.iter().any(|o| o.contains('%')));
}

#[test]
fn pajada_lexico_sozinho_nao_sustenta() {
    // Ten decasyllables mentioning "pampa" but with no redondilha meter
    // and no ABBAACCDDC scheme: the lirica original claimed pajada at
    // 95%; the absorbed version must not.
    let verso = "O pampa imenso guarda o meu cantar sereno";
    let texto = [verso; 10].join("\n");
    let analise = analisar(&texto, &AnaliseConfig::default()).unwrap();
    if let Some(forma) = &analise.forma {
        assert_ne!(forma.codigo, "pajada_gaucha");
    }
}

#[test]
fn folheto_cordel_sextilhas_encadeadas() {
    let sextilha = LEANDRO;
    let texto = format!("{sextilha}\n\n{sextilha}");
    let analise = analisar(&texto, &AnaliseConfig::default()).unwrap();
    let forma = analise.forma.expect("folheto detectado");
    assert_eq!(forma.codigo, "folheto_cordel");
    assert!(forma.confianca_percentual <= 100);
}
