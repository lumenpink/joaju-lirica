//! Alternative scansions with phonological cost and target meter
//! (issue #30, contract schema 1.2).
//!
//! The natural test bench is the ratchet allowlist: the 36 known
//! corpus deviations are poetic licenses decided by the meter. This
//! suite measures how many have their expected count reachable by a
//! finite-cost alternative, and pins the exact unreachable set with
//! reasons, so a regression in either direction is visible. The
//! allowlist itself is untouched: without a target meter the chosen
//! reading is the default, so the ratchet keeps asserting the same
//! deviations.

#![cfg(feature = "serde")]
use joaju_lirica::contract::{analisar, AnaliseConfig};
use joaju_lirica::{
    escandir_poema, gerar_candidatas, gerar_candidatas_com_limite, interpretar_metro_alvo,
    parse_lirica_block, MAX_ALTERNATIVAS_EXPOSTAS, MAX_CANDIDATAS_DISTINTAS,
};
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Debug, Deserialize)]
struct PoemaGabarito {
    id: String,
    #[serde(default)]
    elidir_pontuacao: bool,
    versos_esperados: Vec<usize>,
    texto: String,
}

#[derive(Debug, Deserialize)]
struct VerseDeviation {
    poem: String,
    verse: usize,
    expected: usize,
    actual: usize,
}

#[derive(Debug, Deserialize)]
struct KnownDeviations {
    verse_deviations: Vec<VerseDeviation>,
}

fn gabarito() -> Vec<PoemaGabarito> {
    serde_json::from_str(include_str!("corpus/gabarito_canonico.json")).unwrap()
}

fn config_alvo(alvo: &str) -> AnaliseConfig {
    AnaliseConfig {
        metro_alvo: Some(alvo.to_string()),
        ..AnaliseConfig::default()
    }
}

/// 34 of the 36 allowlisted licenses reach their expected count with
/// a finite-cost alternative. The two that do not have no licensable
/// operation at all:
///
/// - `cruz_sousa_sideracoes` v13, "Vão com os arcanjos formulando
///   ritos" (11, expected 10): no vowel contact anywhere in the verse
///   (`com|os`, `os|arcanjos` meet across consonant codas) and no
///   hiatus/rising diphthong to license; reaching 10 would require
///   eliding a vowel across a consonant coda, which is not sinalefa.
/// - `olavo_bilac_a_um_poeta` v7, "De tal modo que a Musa apareça
///   nua" (11, expected 10): the only syneresis, `nu-a`, merges the
///   final tonic with its post-tonic and is metric-count neutral
///   under Castilho; every other boundary is consonant-initial, so
///   no operation reduces the count.
#[test]
fn corpus_licenses_reachable_by_alternatives() {
    let gabarito = gabarito();
    let known: KnownDeviations =
        serde_json::from_str(include_str!("corpus/known_deviations.json")).unwrap();
    assert_eq!(known.verse_deviations.len(), 36);

    let mut reachable = 0usize;
    let mut unreachable: BTreeSet<(String, usize)> = BTreeSet::new();
    for dev in &known.verse_deviations {
        let poema = gabarito.iter().find(|p| p.id == dev.poem).unwrap();
        let linha = poema
            .texto
            .lines()
            .filter(|l| !l.trim().is_empty())
            .nth(dev.verse - 1)
            .unwrap();
        let candidatas = gerar_candidatas(linha, poema.elidir_pontuacao, false, true);
        // The default candidate is the ratchet's `actual`, at cost 0.
        assert_eq!(candidatas[0].custo, 0, "{} v{}", dev.poem, dev.verse);
        assert!(candidatas[0].eh_padrao());
        assert_eq!(
            candidatas[0].escansao.total_metricas, dev.actual,
            "{} v{} default drifted from the allowlist",
            dev.poem, dev.verse
        );
        // Costs are ordered and every alternative pays at least 1, so
        // no license can invert the default reading.
        assert!(candidatas.windows(2).all(|w| w[0].custo <= w[1].custo));
        assert!(candidatas[1..].iter().all(|c| c.custo >= 1));

        match candidatas
            .iter()
            .find(|c| c.escansao.total_metricas == dev.expected)
        {
            Some(candidata) => {
                reachable += 1;
                assert!(candidata.custo >= 1 && candidata.custo <= 8);
                // With the poem's meter as explicit target, selection
                // picks a reading at the expected count.
                let analise = analisar(linha, &config_alvo(&dev.expected.to_string())).unwrap();
                let verso = &analise.versos[0];
                assert_eq!(
                    verso.total_metricas, dev.expected,
                    "{} v{}",
                    dev.poem, dev.verse
                );
                assert_eq!(verso.selecao.motivo, "metro_alvo");
                assert_eq!(verso.selecao.alvo_atingido, Some(true));
            }
            None => {
                unreachable.insert((dev.poem.clone(), dev.verse));
                // Selection honestly reports the unreached target and
                // keeps the default reading.
                let analise = analisar(linha, &config_alvo(&dev.expected.to_string())).unwrap();
                let verso = &analise.versos[0];
                assert_eq!(verso.total_metricas, dev.actual);
                assert_eq!(verso.selecao.motivo, "metro_alvo_nao_atingido");
                assert_eq!(verso.selecao.alvo_atingido, Some(false));
            }
        }
    }
    assert_eq!(
        reachable, 34,
        "reachable licenses changed; update the documented measurement"
    );
    assert_eq!(
        unreachable,
        BTreeSet::from([
            ("cruz_sousa_sideracoes".to_string(), 13),
            ("olavo_bilac_a_um_poeta".to_string(), 7),
        ]),
        "unreachable license set changed; explain each entry in this test and the PR"
    );
}

/// Without a target meter, schema 1.2 changes nothing that already
/// existed: every corpus verse keeps its default count and tonics,
/// and the chosen alternative is the cost-0 default.
#[test]
fn sem_alvo_leitura_escolhida_e_o_padrao_no_corpus() {
    for poema in gabarito() {
        let analise = analisar(&poema.texto, &AnaliseConfig::default()).unwrap();
        let padrao = escandir_poema(&poema.texto, poema.elidir_pontuacao, false, true, true);
        assert_eq!(analise.versos.len(), poema.versos_esperados.len());
        for (verso, esperado) in analise.versos.iter().zip(padrao.versos.iter()) {
            assert_eq!(
                verso.total_metricas, esperado.total_metricas,
                "{}",
                poema.id
            );
            assert_eq!(verso.tonicas, esperado.esquema_tonico, "{}", poema.id);
            assert_eq!(verso.selecao.motivo, "padrao");
            let escolhida: Vec<_> = verso.alternativas.iter().filter(|a| a.escolhida).collect();
            assert_eq!(escolhida.len(), 1);
            assert_eq!(escolhida[0].custo, 0);
            assert!(escolhida[0].operacoes.is_empty());
            assert_eq!(escolhida[0].atinge_metro_alvo, None);
            // Exposed list: cost-ordered and capped (plus at most the
            // chosen/suggested candidate past the cap).
            assert!(verso.alternativas.len() <= MAX_ALTERNATIVAS_EXPOSTAS + 2);
            assert!(verso
                .alternativas
                .windows(2)
                .all(|w| w[0].custo <= w[1].custo));
        }
    }
}

#[test]
fn metro_alvo_seleciona_menor_custo_que_atinge() {
    // Three-vowel chain verse: default 7 (redondilha maior); target
    // 8 breaks the chain's second link at cost 1.
    let analise = analisar("O poeta é um fingidor", &config_alvo("8")).unwrap();
    let verso = &analise.versos[0];
    assert_eq!(verso.total_metricas, 8);
    assert_eq!(verso.selecao.motivo, "metro_alvo");
    assert_eq!(verso.selecao.total_alvo, Some(8));
    let escolhida = verso.alternativas.iter().find(|a| a.escolhida).unwrap();
    assert_eq!(escolhida.custo, 1);
    assert_eq!(escolhida.operacoes[0].codigo, "dialefa_cadeia");
    assert_eq!(escolhida.atinge_metro_alvo, Some(true));
    // The default remains exposed, marked as not reaching the target.
    let padrao = &verso.alternativas[0];
    assert_eq!(padrao.custo, 0);
    assert!(!padrao.escolhida);
    assert_eq!(padrao.atinge_metro_alvo, Some(false));

    // Target already reached by the default: chosen stays cost 0.
    let analise = analisar("O poeta é um fingidor", &config_alvo("redondilha_maior")).unwrap();
    let verso = &analise.versos[0];
    assert_eq!(verso.total_metricas, 7);
    assert_eq!(verso.selecao.motivo, "metro_alvo");
    assert_eq!(
        verso.selecao.metro_alvo.as_deref(),
        Some("redondilha_maior")
    );
    assert_eq!(
        verso
            .alternativas
            .iter()
            .find(|a| a.escolhida)
            .unwrap()
            .custo,
        0
    );

    // Dialefa license: excessive fusion resolved by the decasyllable.
    let analise = analisar(
        "Onde a chama da vida ainda arde",
        &config_alvo("decassilabo"),
    )
    .unwrap();
    let verso = &analise.versos[0];
    assert_eq!(verso.total_metricas, 10);
    let escolhida = verso.alternativas.iter().find(|a| a.escolhida).unwrap();
    assert_eq!(escolhida.custo, 2);
    assert_eq!(escolhida.operacoes[0].codigo, "dialefa_antes_tonica");

    // Syneresis license (violinos) and fusion after a tonic vowel
    // (lá estava), both from the allowlist.
    let analise = analisar(
        "Cítaras, harpas, bandolins, violinos...",
        &config_alvo("decassilabo"),
    )
    .unwrap();
    assert_eq!(analise.versos[0].total_metricas, 10);
    assert_eq!(
        analise.versos[0]
            .alternativas
            .iter()
            .find(|a| a.escolhida)
            .unwrap()
            .operacoes[0]
            .codigo,
        "sinerese_crescente"
    );
    // The lá-estava reading has tonics [2, 3, 4, 8, 10]: it reaches
    // the generic decasyllable but not the heroic 6-10 pattern.
    let analise = analisar(
        "Também lá estava a singular figura.",
        &config_alvo("decassilabo_heroico"),
    )
    .unwrap();
    assert_eq!(analise.versos[0].total_metricas, 11);
    assert_eq!(analise.versos[0].selecao.motivo, "metro_alvo_nao_atingido");
    let analise = analisar(
        "Também lá estava a singular figura.",
        &config_alvo("decassilabo"),
    )
    .unwrap();
    assert_eq!(analise.versos[0].total_metricas, 10);
    assert_eq!(
        analise.versos[0]
            .alternativas
            .iter()
            .find(|a| a.escolhida)
            .unwrap()
            .operacoes[0]
            .codigo,
        "sinalefa_apos_tonica"
    );
}

#[test]
fn dominante_sugere_sem_impor() {
    // Three decasyllables plus the lá-estava hendecasyllable: without
    // a target the default 11 stands, the 10 reading is flagged as
    // suggested by the stanza-dominant meter, and the verse is
    // ambiguous instead of presented as fact.
    let texto = "Amor é fogo que arde sem se ver,\n\
É ferida que dói e não se sente;\n\
É um contentamento descontente,\n\
Também lá estava a singular figura.";
    let analise = analisar(texto, &AnaliseConfig::default()).unwrap();
    let verso = &analise.versos[3];
    assert_eq!(verso.total_metricas, 11);
    assert_eq!(verso.selecao.motivo, "padrao");
    assert_eq!(verso.selecao.metro_dominante_estrofe, Some(10));
    assert!(verso.ambiguo);
    let sugerida: Vec<_> = verso
        .alternativas
        .iter()
        .filter(|a| a.sugerida_por_dominante)
        .collect();
    assert_eq!(sugerida.len(), 1);
    assert_eq!(sugerida[0].total_metricas, 10);
    assert!(!sugerida[0].escolhida);

    // The same stanza with an explicit target does select it.
    let analise = analisar(texto, &config_alvo("decassilabo")).unwrap();
    assert_eq!(analise.versos[3].total_metricas, 10);
    assert_eq!(analise.versos[3].selecao.motivo, "metro_alvo");
}

#[test]
fn metro_alvo_desconhecido_avisa_e_mantem_padrao() {
    let analise = analisar("O poeta é um fingidor", &config_alvo("verso_livre_x")).unwrap();
    assert_eq!(analise.versos[0].total_metricas, 7);
    assert_eq!(analise.versos[0].selecao.motivo, "metro_alvo_desconhecido");
    assert_eq!(analise.versos[0].selecao.alvo_atingido, None);
    assert!(analise
        .avisos
        .iter()
        .any(|a| a.codigo == "metro_alvo_desconhecido" && a.verso.is_none()));
}

#[test]
fn operacoes_cobrem_cadeia_clitico_dierese_e_marcadores() {
    // Third link of a chain the default keeps in dialefa.
    let candidatas = gerar_candidatas("E que a alma voa serena", true, false, true);
    assert!(candidatas.iter().any(|c| c
        .operacoes
        .iter()
        .any(|op| op.codigo == "sinalefa_cadeia" && op.custo == 2)));

    // Fusion after a tonic vowel into an atonic clitic (É‿um).
    let candidatas = gerar_candidatas("É um contentamento descontente,", true, false, true);
    assert_eq!(candidatas[0].escansao.total_metricas, 10);
    assert!(candidatas.iter().any(|c| {
        c.escansao.total_metricas == 9
            && c.operacoes
                .iter()
                .any(|op| op.codigo == "sinalefa_apos_tonica_clitico")
    }));

    // Dieresis of a rising diphthong (solitário: rio -> ri-o).
    let candidatas = gerar_candidatas("É um andar solitário entre a gente;", true, false, true);
    assert!(candidatas.iter().any(|c| {
        c.escansao.total_metricas == candidatas[0].escansao.total_metricas + 1
            && c.operacoes
                .iter()
                .any(|op| op.codigo == "dierese_crescente")
    }));

    // Manual markers are never toggled: forced hiatus stays hiatus
    // and forced sinalefa stays fused in every candidate.
    let candidatas = gerar_candidatas("Amor é fogo que / arde sem se ver", true, false, true);
    assert!(candidatas
        .iter()
        .all(|c| c.escansao.silabas.iter().all(|s| s.texto != "que_arde")));
    let candidatas = gerar_candidatas("Também lá_estava a singular figura", true, false, true);
    assert!(candidatas
        .iter()
        .all(|c| c.escansao.silabas.iter().any(|s| s.texto == "lá_es")));
}

#[test]
fn ambiguidade_e_limite_de_exposicao() {
    // One common license away from another count: ambiguous.
    let analise = analisar(
        "Amor é fogo que arde sem se ver,",
        &AnaliseConfig::default(),
    )
    .unwrap();
    assert!(analise.versos[0].ambiguo);
    // No licensable operation at all: single reading, not ambiguous.
    let analise = analisar(
        "Vão com os arcanjos formulando ritos",
        &AnaliseConfig::default(),
    )
    .unwrap();
    assert!(!analise.versos[0].ambiguo);
    assert_eq!(analise.versos[0].alternativas.len(), 1);

    // A long verse with many decision points stays capped.
    let longo = "E a alma que a vida e o amor e a dor e o mar e a luz e a flor abraça";
    let analise = analisar(longo, &AnaliseConfig::default()).unwrap();
    assert!(analise.versos[0].alternativas.len() <= MAX_ALTERNATIVAS_EXPOSTAS + 2);
    assert!(analise.versos[0].alternativas.iter().any(|a| a.escolhida));
}

#[test]
fn interpretar_metro_alvo_formatos() {
    assert_eq!(interpretar_metro_alvo("10").unwrap().total, 10);
    assert_eq!(
        interpretar_metro_alvo("Decassílabo Heroico")
            .unwrap()
            .codigo,
        "decassilabo_heroico"
    );
    assert_eq!(
        interpretar_metro_alvo("alexandrino").unwrap().codigo,
        "alexandrino_classico"
    );
    assert_eq!(interpretar_metro_alvo("redondilha-maior").unwrap().total, 7);
    assert!(interpretar_metro_alvo("verso livre").is_none());
    assert!(interpretar_metro_alvo("0").is_none());
    assert!(interpretar_metro_alvo("").is_none());
}

#[test]
fn geracao_limitada_verso_vogal_denso() {
    // Issue #45 regression: before the bound, `a` x100 enumerated
    // ~26k distinct candidates (seconds of CPU, hundreds of MB) and
    // `a` x240 did not finish in 30 s. Generation must stay bounded
    // and say so; the default reading is untouched.
    let verso = vec!["a"; 120].join(" ");
    let geradas = gerar_candidatas_com_limite(&verso, true, false, true);
    assert!(geradas.limitada);
    assert!(geradas.candidatas.len() <= MAX_CANDIDATAS_DISTINTAS);
    assert_eq!(geradas.candidatas[0].custo, 0);
    assert!(geradas.candidatas[0].eh_padrao());
    assert!(geradas
        .candidatas
        .windows(2)
        .all(|w| w[0].custo <= w[1].custo));

    // The contract surfaces the bound as a warning, never silently.
    let analise = analisar(&verso, &AnaliseConfig::default()).unwrap();
    assert!(analise
        .avisos
        .iter()
        .any(|a| a.codigo == "alternativas_limitadas" && a.verso == Some(1)));
    assert_eq!(
        analise.versos[0].total_metricas,
        geradas.candidatas[0].escansao.total_metricas
    );
}

#[test]
fn versos_normais_nao_sao_limitados_nem_encolhem() {
    // Issue #45: verses below the decision threshold keep exactly
    // the pre-fix candidate lists (counts pinned from the unbounded
    // generation) and are never flagged as limited.
    for (verso, esperado) in [
        ("Era o poeta de Teos que a suspendia", 26),
        ("Onde a chama da vida ainda arde", 15),
        ("Murmúrio de água na clepsidra gotejante,", 4),
        ("Amor é fogo que arde sem se ver", 2),
    ] {
        let geradas = gerar_candidatas_com_limite(verso, true, false, true);
        assert!(!geradas.limitada, "{verso}");
        assert_eq!(geradas.candidatas.len(), esperado, "{verso}");
    }
}

#[test]
fn bloco_lirica_metro_seleciona_leitura() {
    let sem_metro = "Também lá estava a singular figura.";
    let (_, poema) = parse_lirica_block(sem_metro).unwrap();
    assert_eq!(poema.versos[0].total_metricas, 11);

    let com_metro = "%% metro=decassilabo\nTambém lá estava a singular figura.";
    let (config, poema) = parse_lirica_block(com_metro).unwrap();
    assert_eq!(config.metro_alvo.as_deref(), Some("decassilabo"));
    assert_eq!(poema.versos[0].total_metricas, 10);
    assert_eq!(poema.estrofes[0].versos[0].total_metricas, 10);
}
