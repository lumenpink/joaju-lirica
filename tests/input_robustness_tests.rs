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
