//! Input robustness (issue #31): Unicode normalization, typographic
//! apostrophes, empty blocks, Typst escaping and numeral warnings.

use joaju_lirica::{
    escandir_poema, escandir_verso, escapar_typst, normalizar_entrada, parse_lirica_block,
    render_typst, LiricaError, PoemaConfig,
};

#[test]
fn nfd_scans_exactly_like_nfc() {
    let nfc = "É ferida que dói e não se sente";
    let nfd = "E\u{0301} ferida que do\u{0301}i e na\u{0303}o se sente";
    let a = escandir_verso(nfc);
    let b = escandir_verso(nfd);
    assert_eq!(a.total_metricas, b.total_metricas);
    assert_eq!(a.esquema_tonico, b.esquema_tonico);
    assert_eq!(
        a.silabas.iter().map(|s| &s.texto).collect::<Vec<_>>(),
        b.silabas.iter().map(|s| &s.texto).collect::<Vec<_>>()
    );
    // Spans slice the normalized line.
    let norm = normalizar_entrada(nfd);
    for s in &b.silabas {
        assert!(norm.get(s.span.clone()).is_some(), "span {:?}", s.span);
    }
}

#[test]
fn typographic_apostrophe_does_not_split_word() {
    let ascii = escandir_verso("minh'alma canta a dor antiga");
    let curly = escandir_verso("minh\u{2019}alma canta a dor antiga");
    assert_eq!(ascii.total_metricas, curly.total_metricas);
    assert_eq!(ascii.esquema_tonico, curly.esquema_tonico);
}

#[test]
fn poem_stores_normalized_original_lines() {
    let poema = escandir_poema(
        "E\u{0301} fogo que arde sem se ver",
        true,
        false,
        true,
        true,
    );
    assert_eq!(poema.linhas_originais[0], "É fogo que arde sem se ver");
    for s in &poema.versos[0].silabas {
        assert!(poema.linhas_originais[0].get(s.span.clone()).is_some());
    }
}

#[test]
fn empty_and_directive_only_blocks_are_empty_block() {
    assert!(matches!(
        parse_lirica_block(""),
        Err(LiricaError::EmptyBlock)
    ));
    assert!(matches!(
        parse_lirica_block("\n\n  \n"),
        Err(LiricaError::EmptyBlock)
    ));
    assert!(matches!(
        parse_lirica_block("%% titulo=Sem versos\n%% autor=Alguém\n"),
        Err(LiricaError::EmptyBlock)
    ));
    assert!(parse_lirica_block("%% titulo=Com verso\nAmor é fogo\n").is_ok());
}

#[test]
fn typst_escapes_markup_in_verse_title_and_author() {
    assert_eq!(
        escapar_typst("#a *b* _c_ @d [e] {f} $g `h` ~i ^j \\k"),
        "\\#a \\*b\\* \\_c\\_ \\@d \\[e\\] \\{f\\} \\$g \\`h\\` \\~i \\^j \\\\k"
    );
    let (config, poema) = parse_lirica_block(
        "%% titulo=# Título *x*\n%% autor=@autora_[y]\nVerso #1 *forte* @casa\n",
    )
    .unwrap();
    let typst = render_typst(&config, &poema);
    assert!(typst.contains("== \\# Título \\*x\\*"), "{typst}");
    assert!(typst.contains("_por \\@autora\\_\\[y\\]_"), "{typst}");
    assert!(typst.contains("Verso \\#1 \\*forte\\* \\@casa"), "{typst}");
    // The renderer's own markup stays unescaped.
    assert!(typst.contains("#align(center)["), "{typst}");
}

#[test]
fn typst_config_default_still_renders() {
    let poema = escandir_poema("Amor é fogo que arde sem se ver", true, false, true, true);
    let typst = render_typst(&PoemaConfig::default(), &poema);
    assert!(typst.contains("Amor é fogo"));
}

// ---- Issue #46: CLI and input hardening ----

#[test]
fn directive_problems_warn_and_clean_blocks_do_not() {
    let (config, _) = parse_lirica_block(
        "%% rima=talvez\n%% diretiva_inventada=1\n%% titulo=Um\n%% titulo=Dois\n%% saida=banana\n%% solta\nAmor é fogo que arde sem se ver\n",
    )
    .unwrap();
    // One warning per problem: invalid boolean, unknown key,
    // duplicate, invalid output mode, malformed line.
    assert_eq!(config.avisos.len(), 5, "avisos: {:?}", config.avisos);
    assert!(
        config.avisos.iter().any(|a| a.contains("rima")),
        "{:?}",
        config.avisos
    );
    assert!(
        config.avisos.iter().any(|a| a.contains("desconhecida")),
        "{:?}",
        config.avisos
    );
    assert!(
        config.avisos.iter().any(|a| a.contains("repetida")),
        "{:?}",
        config.avisos
    );
    assert!(
        config.avisos.iter().any(|a| a.contains("saida")),
        "{:?}",
        config.avisos
    );
    assert!(
        config.avisos.iter().any(|a| a.contains("malformada")),
        "{:?}",
        config.avisos
    );
    // Application semantics preserved: invalid values fall back
    // exactly as before, the later duplicate wins.
    assert!(!config.analisar_rima);
    assert_eq!(config.titulo.as_deref(), Some("Dois"));
    assert_eq!(config.modo_saida, joaju_lirica::ModoSaida::Painel);

    let (limpo, _) = parse_lirica_block(
        "%% titulo=Limpo\n%% rima=false\n%% regra_contagem=absoluta\n%% saida=typst\nAmor é fogo\n",
    )
    .unwrap();
    assert!(limpo.avisos.is_empty(), "avisos: {:?}", limpo.avisos);
    assert!(!limpo.analisar_rima);
    assert!(!limpo.contagem_castilho);
    assert_eq!(limpo.modo_saida, joaju_lirica::ModoSaida::Typst);
}

#[cfg(feature = "serde")]
#[test]
fn override_tonic_values_are_validated() {
    let base = joaju_lirica::AnaliseInput {
        texto: "Amor é fogo que arde sem se ver".to_string(),
        titulo: None,
        autor: None,
        config: joaju_lirica::AnaliseConfig::default(),
        overrides: Vec::new(),
    };
    for tonicas in [vec![999], vec![0], vec![], vec![3, 6, 11]] {
        let mut input = base.clone();
        input.overrides = vec![joaju_lirica::OverrideVerso {
            verso: 1,
            tonicas: tonicas.clone(),
        }];
        let erro = joaju_lirica::analisar_entrada(&input).unwrap_err();
        assert_eq!(
            erro.codigo(),
            "override_tonicas_invalidas",
            "tonicas {tonicas:?}"
        );
    }
    // A fitting override still applies and is flagged.
    let mut input = base.clone();
    input.overrides = vec![joaju_lirica::OverrideVerso {
        verso: 1,
        tonicas: vec![3, 6, 10],
    }];
    let analise = joaju_lirica::analisar_entrada(&input).unwrap();
    assert!(analise.versos[0].override_aplicado);
    assert_eq!(analise.versos[0].tonicas, vec![3, 6, 10]);
}

#[cfg(feature = "serde")]
#[test]
fn signed_metro_alvo_is_unknown_not_a_count() {
    assert!(joaju_lirica::interpretar_metro_alvo("-5").is_none());
    assert!(joaju_lirica::interpretar_metro_alvo("+5").is_none());
    assert_eq!(
        joaju_lirica::interpretar_metro_alvo("5").map(|a| a.total),
        Some(5)
    );
    let config = joaju_lirica::AnaliseConfig {
        metro_alvo: Some("-5".to_string()),
        ..Default::default()
    };
    let analise = joaju_lirica::analisar("Amor é fogo que arde sem se ver", &config).unwrap();
    assert!(analise
        .avisos
        .iter()
        .any(|a| a.codigo == "metro_alvo_desconhecido"));
    assert_eq!(analise.versos[0].selecao.motivo, "metro_alvo_desconhecido");
    assert_eq!(analise.versos[0].selecao.metro_alvo, None);
}

#[cfg(feature = "serde")]
#[test]
fn out_of_domain_text_warns_instead_of_silent_invention() {
    let analise = joaju_lirica::analisar(
        "هذا بيت من الشعر العربي الجميل",
        &joaju_lirica::AnaliseConfig::default(),
    )
    .unwrap();
    assert!(analise
        .avisos
        .iter()
        .any(|a| a.codigo == "texto_fora_do_dominio" && a.verso == Some(1)));
    let latino = joaju_lirica::analisar(
        "Amor é fogo que arde sem se ver",
        &joaju_lirica::AnaliseConfig::default(),
    )
    .unwrap();
    assert!(!latino
        .avisos
        .iter()
        .any(|a| a.codigo == "texto_fora_do_dominio"));
}

#[cfg(feature = "serde")]
#[test]
fn invalid_directives_in_contract_text_warn() {
    let analise = joaju_lirica::analisar(
        "%% rima=talvez\n%% inventada=1\nAmor é fogo que arde sem se ver",
        &joaju_lirica::AnaliseConfig::default(),
    )
    .unwrap();
    let diretivas: Vec<_> = analise
        .avisos
        .iter()
        .filter(|a| a.codigo == "diretiva_invalida")
        .collect();
    assert_eq!(diretivas.len(), 2, "avisos: {:?}", analise.avisos);
}

#[cfg(feature = "serde")]
#[test]
fn numerals_warn_in_contract_and_never_silently() {
    let analise = joaju_lirica::analisar(
        "Em 2026 eu canto o amor",
        &joaju_lirica::AnaliseConfig::default(),
    )
    .unwrap();
    assert!(analise
        .avisos
        .iter()
        .any(|a| a.codigo == "numero_ignorado" && a.verso == Some(1)));
    let so_numero = joaju_lirica::analisar("123", &joaju_lirica::AnaliseConfig::default()).unwrap();
    assert_eq!(so_numero.versos[0].total_metricas, 0);
    assert!(so_numero
        .avisos
        .iter()
        .any(|a| a.codigo == "numero_ignorado"));
}
