use joaju_lirica::{escandir_verso, parse_lirica_block};

#[test]
fn test_camoes_decassilabo_heroico() {
    let versos = [
        "Amor é fogo que arde sem se ver,",
        "É ferida que dói e não se sente;",
        "É um contentamento descontente,",
        "É dor que desatina sem doer.",
    ];

    for v in versos {
        let esc = escandir_verso(v);
        assert_eq!(
            esc.total_metricas, 10,
            "Verso '{}' deve ter exatamente 10 sílabas métricas, teve {}",
            v, esc.total_metricas
        );
        assert!(
            esc.classificacao
                .as_deref()
                .unwrap()
                .contains("Decassílabo"),
            "Verso '{}' deve ser classificado como Decassílabo",
            v
        );
    }

    // Verify sinalefa between "que" and "arde" on verse 1
    let escansao = escandir_verso("Amor é fogo que arde sem se ver");
    let fusao_opt = escansao.silabas.iter().find(|s| s.texto.contains('_'));
    assert!(fusao_opt.is_some(), "Expected elision between que and arde");
    let fusao = fusao_opt.unwrap();
    assert_eq!(fusao.texto, "que_ar");
    assert!(fusao.fusao);
    assert!(fusao.tonica);

    // Verify hiatus on tonic monosyllable "É" and "dói"
    let esc2 = escandir_verso("É ferida que dói e não se sente;");
    assert!(
        !esc2.silabas.iter().any(|s| s.texto.contains("dói_e")),
        "dói não deve elidir com e"
    );

    let esc3 = escandir_verso("É um contentamento descontente,");
    assert!(
        !esc3.silabas.iter().any(|s| s.texto.contains("É_um")),
        "É não deve elidir com um"
    );
}

#[test]
fn test_hiatos_deterministas_sem_acento_vs_com_acento() {
    let esc_poesia = escandir_verso("poesia");
    let textos_poesia: Vec<&str> = esc_poesia
        .silabas
        .iter()
        .map(|s| s.texto.as_str())
        .collect();
    assert_eq!(textos_poesia, vec!["po", "e", "si", "a"]);
    assert_eq!(esc_poesia.total_metricas, 3); // Castilho stops at "si"

    let esc_historia = escandir_verso("história");
    let textos_historia: Vec<&str> = esc_historia
        .silabas
        .iter()
        .map(|s| s.texto.as_str())
        .collect();
    assert_eq!(textos_historia, vec!["his", "tó", "ria"]);
    assert_eq!(esc_historia.total_metricas, 2); // Castilho stops at "tó"

    let esc_rua = escandir_verso("rua");
    let textos_rua: Vec<&str> = esc_rua.silabas.iter().map(|s| s.texto.as_str()).collect();
    assert_eq!(textos_rua, vec!["ru", "a"]);
    assert_eq!(esc_rua.total_metricas, 1);
}

#[test]
fn test_pontuacao_bloqueia_sinalefa() {
    // Punctuation blocks sinalefa only when eliding it is explicitly
    // disabled; the default matches the canonical corpus (issue #26).
    let verso_virgula = "Fogo, ardente sem se ver";
    let esc = joaju_lirica::escandir_verso_com_opcoes(verso_virgula, false, false, true);

    // "Fogo," ends with comma, so it should not merge with "ar"
    let fusoes: Vec<&str> = esc
        .silabas
        .iter()
        .filter(|s| s.fusao)
        .map(|s| s.texto.as_str())
        .collect();
    assert!(
        !fusoes.iter().any(|s| s.contains("go_ar")),
        "Comma should block sinalefa"
    );
}

#[test]
fn test_overrides_manuais() {
    let verso_split = "A ru/a clara";
    let esc = escandir_verso(verso_split);
    let sils: Vec<&str> = esc.silabas.iter().map(|s| s.texto.as_str()).collect();
    assert!(sils.contains(&"ru"));
    assert!(sils.contains(&"a"));

    let verso_fusao = "alma_pura";
    let esc_f = escandir_verso(verso_fusao);
    assert!(esc_f.silabas.iter().any(|s| s.fusao));
}

#[test]
fn test_spans_de_bytes_utf8() {
    let verso = "é ferida que dói";
    let esc = escandir_verso(verso);

    for s in &esc.silabas {
        let slice = &verso[s.span.clone()];
        assert!(!slice.is_empty());
        if !s.fusao {
            assert_eq!(slice, s.texto);
        }
    }
}

#[test]
fn test_parse_bloco_lirica_com_diretivas() {
    let bloco = r#"%% titulo = Soneto
%% metro = decassilabo
%% elidir_pontuacao = true

Fogo, ardente sem se ver
"#;

    let (config, poem) = parse_lirica_block(bloco).expect("Failed to parse block");
    assert_eq!(config.titulo.as_deref(), Some("Soneto"));
    assert_eq!(config.metro_alvo.as_deref(), Some("decassilabo"));
    assert!(config.elidir_pontuacao);
    assert_eq!(poem.versos.len(), 1);
    // With elidir_pontuacao = true, the comma does NOT block sinalefa between "go" and "ar":
    assert!(poem.versos[0]
        .silabas
        .iter()
        .any(|s| s.fusao && s.texto.contains("go_ar")));
}

#[test]
fn test_defaults_match_canonical_corpus_configuration() {
    // Issue #26: the validated corpus configuration elides punctuation, so
    // the API defaults must do the same instead of silently diverging.
    assert!(joaju_lirica::PoemaConfig::default().elidir_pontuacao);
    let esc = escandir_verso("Fogo, ardente sem se ver");
    assert!(
        esc.silabas
            .iter()
            .any(|s| s.fusao && s.texto.contains("go_ar")),
        "default scansion must not let the comma block sinalefa: {:?}",
        esc.silabas.iter().map(|s| &s.texto).collect::<Vec<_>>()
    );
}

#[test]
fn test_redondilha_maior_goncalves_dias() {
    // "Minha terra tem palmeiras" -> Mi-nha ter-ra tem pal-mei-(ras) = 7 syllables
    let verso = "Minha terra tem palmeiras";
    let esc = escandir_verso(verso);
    assert_eq!(esc.total_metricas, 7);
    assert_eq!(esc.classificacao.as_deref(), Some("Redondilha Maior"));
}

#[test]
fn test_monossilabos_atonos_vs_tonicos() {
    let verso = "O sol brilha no mar";
    let esc = escandir_verso(verso);
    // 'O' atonic, 'sol' tonic, 'bri' tonic, 'lha' atonic, 'no' atonic, 'mar' tonic
    assert!(esc.esquema_tonico.contains(&2)); // sol
    assert!(esc.esquema_tonico.contains(&3)); // bri
    assert!(esc.esquema_tonico.contains(&6)); // mar
}

#[test]
fn test_render_painel_e_typst() {
    use joaju_lirica::{render_painel, render_typst};

    let bloco = r#"%% titulo = Canção do Exílio
%% autor = Gonçalves Dias
%% metro = redondilha_maior

Minha terra tem palmeiras
Onde canta o Sabiá
"#;

    let (config, poem) = parse_lirica_block(bloco).unwrap();
    let painel = render_painel(&poem);
    assert!(painel.contains("Minha terra tem palmeiras"));
    assert!(painel.contains("Redondilha Maior"));

    let typst = render_typst(&config, &poem);
    assert!(typst.contains("== Canção do Exílio"));
    assert!(typst.contains("_por Gonçalves Dias_"));
    assert!(typst.contains("#grid"));
}

#[test]
fn test_edge_cases_espacos_e_pontuacao() {
    let vazio = escandir_verso("");
    assert_eq!(vazio.total_metricas, 0);

    let so_espacos = escandir_verso("   \t  \n  ");
    assert_eq!(so_espacos.total_metricas, 0);

    let so_pontuacao = escandir_verso("... !? —");
    assert_eq!(so_pontuacao.total_metricas, 0);
}

#[test]
fn test_forcar_hiato_entre_palavras() {
    // Sem barra: elide naturalmente ("que_ar" é a única métrica sob Castilho)
    let com_elisao = escandir_verso("que arde");
    assert!(
        com_elisao.silabas.iter().any(|s| s.fusao),
        "Sem barra deve haver sinalefa"
    );
    assert_eq!(com_elisao.total_metricas, 1);

    // Com barra entre palavras: forçar hiato impede elisão ("que" = 1, "ar" = 2)
    let hiato_espacos = escandir_verso("que / arde");
    assert!(
        !hiato_espacos.silabas.iter().any(|s| s.fusao),
        "'que / arde' deve forçar hiato"
    );
    assert_eq!(hiato_espacos.total_metricas, 2);

    let hiato_colado_esq = escandir_verso("que/ arde");
    assert!(
        !hiato_colado_esq.silabas.iter().any(|s| s.fusao),
        "'que/ arde' deve forçar hiato"
    );
    assert_eq!(hiato_colado_esq.total_metricas, 2);

    let hiato_colado_dir = escandir_verso("que /arde");
    assert!(
        !hiato_colado_dir.silabas.iter().any(|s| s.fusao),
        "'que /arde' deve forçar hiato"
    );
    assert_eq!(hiato_colado_dir.total_metricas, 2);
}

#[test]
fn test_mudanca_manual_de_tonica() {
    // 'que' é normalmente átono
    let que_normal = escandir_verso("que");
    assert_eq!(que_normal.esquema_tonico.len(), 0);

    // 'que'' com apóstrofo vira tônico
    let que_tonico = escandir_verso("que'");
    assert_eq!(que_tonico.esquema_tonico, vec![1]);

    // 'fogo' é paroxítona natural: [fo]-go
    let fogo_normal = escandir_verso("fogo");
    assert_eq!(fogo_normal.esquema_tonico, vec![1]);

    // 'fogo'' com apóstrofo na última sílaba vira oxítona: fo-[go]
    let fogo_oxitona = escandir_verso("fogo'");
    assert_eq!(fogo_oxitona.esquema_tonico, vec![2]);

    // Sendo oxítona, a tônica final bloqueia elisão seguinte e recalcula o verso
    let verso_oxitona = escandir_verso("fogo' arde");
    assert!(
        !verso_oxitona.silabas.iter().any(|s| s.fusao),
        "fogo' oxítona não deve elidir com arde"
    );
}

#[test]
fn test_analise_rimas_e_icones() {
    use joaju_lirica::{analisar_esquema_rimas, icone_metro};

    let linhas = vec![
        "Amor é fogo que arde sem se ver,".to_string(),
        "É ferida que dói e não se sente;".to_string(),
        "É um contentamento descontente,".to_string(),
        "É dor que desatina sem doer.".to_string(),
    ];

    let (rimas, esquema) = analisar_esquema_rimas(&linhas);
    assert_eq!(esquema.as_deref(), Some("ABBA"));
    assert_eq!(rimas[0].as_ref().unwrap().letra, "A");
    assert_eq!(rimas[1].as_ref().unwrap().letra, "B");
    assert_eq!(rimas[2].as_ref().unwrap().letra, "B");
    assert_eq!(rimas[3].as_ref().unwrap().letra, "A");

    assert_eq!(icone_metro("Decassílabo Heroico"), "⚔️");
    assert_eq!(icone_metro("Decassílabo Sáfico"), "🏛️");
    assert_eq!(icone_metro("Redondilha Maior"), "🌿");
    assert_eq!(icone_metro("Alexandrino Clássico"), "👑");
}

#[test]
fn test_verso14_camoes_decassilabo() {
    let esc = escandir_verso("Se tão contrário a si é o mesmo Amor?");
    println!(
        "Verso 14 escansao: {:?}",
        esc.silabas.iter().map(|s| &s.texto).collect::<Vec<_>>()
    );
    println!("Total metricas: {}", esc.total_metricas);
    assert_eq!(
        esc.total_metricas, 10,
        "Verso 14 de Camões deve ser decassílabo exato"
    );
}

#[test]
fn test_ditongo_ao_e_versos_canonicos() {
    use joaju_lirica::escandir_verso_com_opcoes;

    // "ao" e "aos" devem ser uma única sílaba átona
    let esc_ao = escandir_verso("ao");
    assert_eq!(esc_ao.silabas.len(), 1, "ao deve ser 1 sílaba só");
    assert_eq!(esc_ao.silabas[0].texto, "ao");
    assert!(!esc_ao.silabas[0].tonica, "ao deve ser átono");

    let esc_aos = escandir_verso("aos");
    assert_eq!(esc_aos.silabas.len(), 1, "aos deve ser 1 sílaba só");
    assert_eq!(esc_aos.silabas[0].texto, "aos");
    assert!(!esc_aos.silabas[0].tonica, "aos deve ser átono");

    // Camões, "Eu cantarei de amor tão docemente", verse 4 (public domain;
    // replaced a Vinicius de Moraes verse removed for licensing, issue #26)
    let v8 = "Faça sentir ao peito que não sente.";
    let esc_v8 = escandir_verso_com_opcoes(v8, true, false, true);
    assert_eq!(
        esc_v8.total_metricas, 10,
        "Camões verse 4 must scan as an exact decasyllable, got {}",
        esc_v8.total_metricas
    );
    assert!(
        esc_v8
            .classificacao
            .as_deref()
            .unwrap()
            .contains("Decassílabo"),
        "Verso 8 deve ser classificado como Decassílabo"
    );

    // Bocage, "Já Bocage não sou", verse 2 (public domain)
    let v1 = "Meu estro vai parar desfeito em vento...";
    let esc_v1 = escandir_verso_com_opcoes(v1, true, false, true);
    assert_eq!(
        esc_v1.total_metricas, 10,
        "Bocage verse 2 must scan as an exact decasyllable, got {}",
        esc_v1.total_metricas
    );
}

#[test]
fn test_gorjeiam_e_override_apostrofo() {
    // 1. gorjeiam natural é paroxítona em -am
    let esc1 = escandir_verso("As aves que aqui gorjeiam,");
    assert_eq!(
        esc1.total_metricas, 7,
        "Canção do Exílio v3 deve ser redondilha maior"
    );
    assert_eq!(esc1.classificacao.as_deref(), Some("Redondilha Maior"));

    // 2. apóstrofo manual define a tônica com precisão
    let esc2 = escandir_verso("gorjei'am");
    assert_eq!(esc2.esquema_tonico, vec![2]);

    let esc3 = escandir_verso("fogo'");
    assert_eq!(esc3.esquema_tonico, vec![2]);

    let esc4 = escandir_verso("a'mor");
    assert_eq!(esc4.esquema_tonico, vec![1]);
}

#[test]
fn test_sinalefa_terciaria_clitico_atono_intermediario() {
    // 1. Caso canônico: "O horizonte da serra a alvorecer" deve ser decassílabo (10 sílabas)
    let esc = escandir_verso("O horizonte da serra a alvorecer");
    assert_eq!(
        esc.total_metricas, 10,
        "Verso 'O horizonte da serra a alvorecer' deve ser decassílabo de 10 sílabas, teve {}",
        esc.total_metricas
    );
    assert!(
        esc.classificacao
            .as_deref()
            .unwrap_or("")
            .contains("Decassílabo"),
        "Deve ser classificado como Decassílabo, foi {:?}",
        esc.classificacao
    );
    assert_eq!(
        esc.esquema_tonico,
        vec![3, 6, 10],
        "Tônicas devem ser [3, 6, 10]"
    );
    assert!(
        esc.silabas.iter().any(|s| s.texto == "ra_a_al"),
        "Sílaba 7 deve ser fusão terciária 'ra_a_al', sílabas foram: {:?}",
        esc.silabas.iter().map(|s| &s.texto).collect::<Vec<_>>()
    );

    // 2. A cadeia pode terminar em sílaba tônica lexical (issue #34):
    // serra‿a‿águia funde os três núcleos e o verso vira redondilha maior.
    let esc_tonica = escandir_verso("A serra a águia viu passar");
    assert!(
        esc_tonica.silabas.iter().any(|s| s.texto == "ra_a_á"),
        "Cadeia com ponte artigo deve absorver a tônica final: {:?}",
        esc_tonica
            .silabas
            .iter()
            .map(|s| &s.texto)
            .collect::<Vec<_>>()
    );
    assert_eq!(esc_tonica.total_metricas, 7);

    // 3. Mutação: com elisão de pontuação desativada, a vírgula bloqueia a sinalefa
    let esc_virgula = joaju_lirica::escandir_verso_com_opcoes(
        "O horizonte da serra, a alvorecer",
        false,
        false,
        true,
    );
    assert!(
        !esc_virgula.silabas.iter().any(|s| s.texto.contains("ra_a")),
        "Vírgula após serra deve bloquear a sinalefa"
    );

    // 4. Mutação: barra / força hiato
    let esc_hiato = escandir_verso("O horizonte da serra / a alvorecer");
    assert!(
        !esc_hiato.silabas.iter().any(|s| s.texto.contains("ra_a")),
        "Barra / deve forçar hiato"
    );

    // 5. Cadeia encabeçada por palavra funcional mantém a dialefa clássica
    // (como | o acidente), mesmo com timbres que fundiriam após palavra
    // lexical; o verso de Camões continua decassílabo.
    let esc_hetero = escandir_verso("Que como o acidente em seu sujeito");
    assert!(
        !esc_hetero
            .silabas
            .iter()
            .any(|s| s.texto.contains("mo_o_a")),
        "Cadeia encabeçada por 'como' não deve fazer fusão terciária"
    );
    assert_eq!(esc_hetero.total_metricas, 10);
}

#[test]
fn test_decassilabo_martelo_precedencia() {
    use joaju_lirica::{classificar_ritmo, escandir_verso_com_opcoes};

    assert_eq!(
        classificar_ritmo(10, &[3, 6, 10]).as_deref(),
        Some("Decassílabo Martelo")
    );
    assert_eq!(
        classificar_ritmo(10, &[2, 6, 10]).as_deref(),
        Some("Decassílabo Heroico")
    );

    let esc = escandir_verso_com_opcoes("Eu nasci no sertão de Pernambuco", true, false, true);
    assert_eq!(esc.total_metricas, 10);
    assert_eq!(esc.classificacao.as_deref(), Some("Decassílabo Martelo"));
}

#[test]
fn test_tonic_computed_on_base_before_clitics() {
    // Enclisis: stress belongs to the verb base, never to the pronoun.
    assert_eq!(escandir_verso("fala-me").esquema_tonico, vec![1]); // FA-la-me
    assert_eq!(escandir_verso("cantando-lhe").esquema_tonico, vec![2]); // can-TAN-do-lhe
    assert_eq!(escandir_verso("guia-me").esquema_tonico, vec![1]); // GUI-a-me
    assert_eq!(escandir_verso("ama-me").esquema_tonico, vec![1]); // A-ma-me
    assert_eq!(escandir_verso("transforma-se").esquema_tonico, vec![2]); // trans-FOR-ma-se

    // Mesoclisis: stress falls on the future/conditional ending, and the
    // clitic boundary fuses vowel contact (dir-lhe‿ei, falar-te‿ia).
    assert_eq!(escandir_verso("dir-lhe-ei").esquema_tonico, vec![2]); // dir-lhe‿EI
    assert_eq!(escandir_verso("falar-te-ia").esquema_tonico, vec![3]); // fa-lar-te‿I-a
}

#[test]
fn test_unstressed_a_crase_and_function_words() {
    // à/às are unstressed contractions, like ao/aos.
    assert!(escandir_verso("à").esquema_tonico.is_empty());
    assert!(escandir_verso("às").esquema_tonico.is_empty());
    let esc = escandir_verso("sento à mesa");
    assert_eq!(esc.esquema_tonico, vec![1, 3]); // SEN-to à ME-sa

    // Polysyllabic function words carry no metric prominence.
    let esc = escandir_verso("para ti pelo caminho");
    assert_eq!(esc.esquema_tonico, vec![3, 7]); // para TI pelo ca-MI-nho
    let esc = escandir_verso("sobre a mesa entre nós");
    // so-bre_a ME-sa_en-tre NÓS: only mesa and nós are tonic.
    assert_eq!(esc.esquema_tonico, vec![3, 6]);
}

#[test]
fn test_elision_apostrophe_is_not_a_stress_marker() {
    // Poetic elision spelling must not produce spurious tonics.
    assert_eq!(escandir_verso("p'ra chamar").esquema_tonico, vec![3]);
    assert_eq!(escandir_verso("minh'alma canta").esquema_tonico, vec![2, 4]);
    assert_eq!(escandir_verso("n'alma").esquema_tonico, vec![1]);

    // The manual marker (apostrophe after a vowel) keeps working.
    assert_eq!(escandir_verso("que'").esquema_tonico, vec![1]);
    assert_eq!(escandir_verso("fogo'").esquema_tonico, vec![2]);
    assert_eq!(escandir_verso("a'mor").esquema_tonico, vec![1]);
}

#[test]
fn test_meter_classification_by_pattern_not_subset() {
    use joaju_lirica::{classificar_ritmo, classificar_ritmo_com_fronteiras};

    // Camões sonnet verses are heroic, not martelo: competing tonics on
    // 2/4 ("Amor é fogo...") and on 8 ("Transforma-se...") disqualify the
    // 3-6-10 pattern even though 3, 6 and 10 are present.
    let amor = escandir_verso("Amor é fogo que arde sem se ver");
    assert_eq!(amor.classificacao.as_deref(), Some("Decassílabo Heroico"));
    let transforma = escandir_verso("Transforma-se o amador na cousa amada");
    assert_eq!(
        transforma.classificacao.as_deref(),
        Some("Decassílabo Heroico")
    );

    // A tonic on the 5th syllable vetoes Martelo: these heroic Camões
    // verses (1-3-5-6-10) must not come out as martelo.
    for verso in [
        "É querer estar preso por vontade",
        "É servir a quem vence, o vencedor",
    ] {
        let esc = escandir_verso(verso);
        assert_eq!(esc.esquema_tonico, vec![1, 3, 5, 6, 10], "'{verso}'");
        assert_eq!(
            esc.classificacao.as_deref(),
            Some("Decassílabo Heroico"),
            "'{verso}' deve ser heroico, não martelo"
        );
    }
    assert_eq!(
        classificar_ritmo(10, &[1, 3, 5, 6, 10]).as_deref(),
        Some("Decassílabo Heroico")
    );

    // A real martelo verse (3-6-10, no tonic on the 5th) still
    // classifies as martelo.
    let martelo = escandir_verso("O horizonte da serra a alvorecer");
    assert_eq!(martelo.esquema_tonico, vec![3, 6, 10]);
    assert_eq!(
        martelo.classificacao.as_deref(),
        Some("Decassílabo Martelo")
    );

    // Sáfico requires the full 4-8-10 pattern; 4+10 alone is a plain
    // decasyllable, and a tonic on 6 makes it heroic.
    assert_eq!(
        classificar_ritmo(10, &[4, 8, 10]).as_deref(),
        Some("Decassílabo Sáfico")
    );
    assert_eq!(
        classificar_ritmo(10, &[4, 10]).as_deref(),
        Some("Decassílabo")
    );
    assert_eq!(
        classificar_ritmo(10, &[4, 6, 8, 10]).as_deref(),
        Some("Decassílabo Heroico")
    );

    // Redondilhas require a tonic pattern, not just the syllable count.
    assert_eq!(
        classificar_ritmo(7, &[3, 5, 7]).as_deref(),
        Some("Redondilha Maior")
    );
    assert_eq!(
        classificar_ritmo(7, &[2, 4, 7]).as_deref(),
        Some("Heptassílabo")
    );
    assert_eq!(
        classificar_ritmo(5, &[2, 5]).as_deref(),
        Some("Redondilha Menor")
    );
    assert_eq!(
        classificar_ritmo(5, &[1, 4, 5]).as_deref(),
        Some("Pentassílabo")
    );

    // Alexandrine requires tonics on 6 and 12 plus a caesura: a word
    // boundary after the 6th metric syllable.
    assert_eq!(
        classificar_ritmo_com_fronteiras(12, &[6, 12], &[6, 12]).as_deref(),
        Some("Alexandrino Clássico")
    );
    assert_eq!(
        classificar_ritmo_com_fronteiras(12, &[6, 12], &[5, 12]).as_deref(),
        Some("Dodecassílabo")
    );
    assert_eq!(
        classificar_ritmo(12, &[6, 12]).as_deref(),
        Some("Dodecassílabo")
    );
}

#[test]
fn test_three_vowel_elision_chains_issue34() {
    // Copula bridge, heterogeneous timbres: poeta‿é‿um, afaga‿é‿a.
    let esc = escandir_verso("O poeta é um fingidor.");
    assert_eq!(esc.total_metricas, 7);
    assert!(esc.silabas.iter().any(|s| s.texto == "ta_é_um" && s.fusao));
    let esc = escandir_verso("A mão que afaga é a mesma que apedreja.");
    assert_eq!(esc.total_metricas, 10);
    assert!(esc.silabas.iter().any(|s| s.texto == "ga_é_a"));

    // Atonic clitic/article/conjunction bridges, ending atonic or tonic.
    for (verso, fusao) in [
        ("Mas que venho a estranhar, se estão presentes", "nho_a_es"),
        ("Mas que na forma se disfarce o emprego", "ce_o_em"),
        ("Vinda do Olimpo, a um novo deus servia.", "po_a_um"),
        ("Abertos para o Amor e para a Morte!", "ra_o_A"),
        ("Uma ave canta, ao longe; o ar pesado estremece", "ge_o_ar"),
        ("Gira, a entreter a razão,", "ra_a_en"),
        ("Perdeste o senso!\" E eu vos direi, no entanto,", "so_E_eu"),
        ("Toca-a, e do ouvido aproximando-a, às bordas", "ca_a_e"),
    ] {
        let esc = escandir_verso(verso);
        assert!(
            esc.silabas.iter().any(|s| s.texto == fusao),
            "'{verso}' deve conter a fusão terciária '{fusao}': {:?}",
            esc.silabas.iter().map(|s| &s.texto).collect::<Vec<_>>()
        );
    }

    // Spans of a fused chain cover the whole chain in the original text.
    let verso = "O poeta é um fingidor.";
    let esc = escandir_verso(verso);
    let fusao = esc.silabas.iter().find(|s| s.texto == "ta_é_um").unwrap();
    assert_eq!(&verso[fusao.span.clone()], "ta é um");

    // Manual overrides still win over the chain rule.
    let esc = escandir_verso("O poeta / é um fingidor.");
    assert!(!esc.silabas.iter().any(|s| s.texto.contains("ta_é")));
    let esc = escandir_verso("Que como o_ acidente em seu sujeito");
    assert!(esc.silabas.iter().any(|s| s.texto.contains("o_a")));
}

#[test]
fn test_hiatus_guards_issue34() {
    // Tonic accented high vowel after a lexical word keeps hiatus.
    let esc = escandir_verso("Manchei!... Oh! Se me creste, gente ímpia,");
    assert_eq!(esc.total_metricas, 10);
    assert!(!esc.silabas.iter().any(|s| s.texto.contains("te_ím")));
    let esc = escandir_verso("Cuja ventura única consiste");
    assert_eq!(esc.total_metricas, 10);

    // But atonic before a tonic lexical syllable fuses by default.
    let esc = escandir_verso("Amor é fogo que arde sem se ver");
    assert!(esc.silabas.iter().any(|s| s.texto == "que_ar"));
    let esc = escandir_verso("Sete anos de pastor Jacob servia");
    assert_eq!(esc.total_metricas, 10);

    // No sinalefa after a tonic vowel into a lexical word, and the
    // corpus keeps hiatus before articles there too (É | um...).
    let esc = escandir_verso("É um contentamento descontente,");
    assert_eq!(esc.total_metricas, 10);
    assert!(!esc.silabas.iter().any(|s| s.texto == "É_um"));
    let esc = escandir_verso("Também lá estava a singular figura.");
    assert!(!esc.silabas.iter().any(|s| s.texto.contains("lá_es")));

    // Lexical hiatus: ainda, rainha, bainha, -aindo gerunds.
    assert_eq!(escandir_verso("ainda").silabas.len(), 3);
    assert_eq!(escandir_verso("rainha").silabas.len(), 3);
    assert_eq!(escandir_verso("bainha").silabas.len(), 3);
    assert_eq!(escandir_verso("caindo").silabas.len(), 3);
    assert_eq!(escandir_verso("painel").silabas.len(), 2);
    let esc = escandir_verso("Fumam ainda nas desertas praias");
    assert_eq!(esc.total_metricas, 10);
}
