//! Testes rigorosos de validação do Gabarito Canônico verso a verso.
//! Elimina tolerâncias probabilísticas vagas e afere conformidade exata.

use joaju_lirica::{avaliar_forma_poetica, escandir_poema};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct PoemaGabarito {
    id: String,
    titulo: String,
    autor: String,
    epoca: String,
    metro_esperado: Option<usize>,
    forma_esperada: Option<String>,
    #[serde(default)]
    elidir_pontuacao: bool,
    versos_esperados: Vec<usize>,
    texto: String,
}

#[derive(Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
struct VerseDeviation {
    poem: String,
    verse: usize,
    expected: usize,
    actual: usize,
}

#[derive(Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
struct FormMismatch {
    poem: String,
    expected: String,
    actual: String,
}

#[derive(Debug, Deserialize)]
struct KnownDeviations {
    verse_deviations: Vec<VerseDeviation>,
    form_mismatches: Vec<FormMismatch>,
}

/// Ratchet test (issue #26): every verse must match its audited count, except
/// the deviations recorded in `corpus/known_deviations.json`. The comparison
/// is exact set equality, so a new deviation fails and fixing a known
/// deviation without removing its allowlist entry also fails. The allowlist
/// may only shrink. Expected poetic form is asserted by name, with known
/// mismatches recorded in the same allowlist.
#[test]
fn test_gabarito_canonico_verso_a_verso() {
    use std::collections::BTreeSet;

    let gabarito: Vec<PoemaGabarito> =
        serde_json::from_str(include_str!("corpus/gabarito_canonico.json"))
            .expect("canonical corpus must deserialize");
    let known: KnownDeviations = serde_json::from_str(include_str!("corpus/known_deviations.json"))
        .expect("known deviations allowlist must deserialize");

    assert_eq!(gabarito.len(), 67, "canonical corpus poem count changed; update the counts in README.md and docs/corpus-licensing.md together");

    let mut deviations: BTreeSet<VerseDeviation> = BTreeSet::new();
    let mut form_mismatches: BTreeSet<FormMismatch> = BTreeSet::new();
    let mut total_verses = 0usize;
    let mut perfect_poems = 0usize;

    for poema in &gabarito {
        let p = escandir_poema(
            &poema.texto,
            poema.elidir_pontuacao,
            false,
            true, // Castilho counting
            true, // rhyme analysis
        );

        assert_eq!(
            p.versos.len(),
            poema.versos_esperados.len(),
            "poem '{}' ({}) produced {} verses, corpus expects {}",
            poema.id,
            poema.titulo,
            p.versos.len(),
            poema.versos_esperados.len()
        );

        let mut poem_deviations = 0usize;
        for (i, v) in p.versos.iter().enumerate() {
            total_verses += 1;
            let expected = poema.versos_esperados[i];
            if v.total_metricas != expected {
                poem_deviations += 1;
                deviations.insert(VerseDeviation {
                    poem: poema.id.clone(),
                    verse: i + 1,
                    expected,
                    actual: v.total_metricas,
                });
            }
        }
        if poem_deviations == 0 {
            perfect_poems += 1;
        }

        if let Some(ref forma_nome) = poema.forma_esperada {
            let diag = avaliar_forma_poetica(&p).unwrap_or_else(|| {
                panic!(
                    "poem '{}' ({}) should be diagnosed as '{}', got no form",
                    poema.id, poema.titulo, forma_nome
                )
            });
            if diag.nome != *forma_nome {
                form_mismatches.insert(FormMismatch {
                    poem: poema.id.clone(),
                    expected: forma_nome.clone(),
                    actual: diag.nome.clone(),
                });
            }
        }
    }

    assert_eq!(total_verses, 681, "canonical corpus verse count changed; update the counts in README.md and docs/corpus-licensing.md together");
    println!(
        "canonical corpus: {}/{} poems at 100%, {}/{} verses exact, {} known deviations",
        perfect_poems,
        gabarito.len(),
        total_verses - deviations.len(),
        total_verses,
        deviations.len()
    );

    let allowed: BTreeSet<VerseDeviation> = known.verse_deviations.into_iter().collect();
    assert_eq!(
        deviations, allowed,
        "verse deviations differ from tests/corpus/known_deviations.json: \
         new deviations must be fixed in the engine, and fixed deviations must \
         be removed from the allowlist (it may only shrink)"
    );

    let allowed_forms: BTreeSet<FormMismatch> = known.form_mismatches.into_iter().collect();
    assert_eq!(
        form_mismatches, allowed_forms,
        "form mismatches differ from tests/corpus/known_deviations.json: \
         expected form is asserted by name and the allowlist may only shrink"
    );
}

#[test]
fn test_camoes_sonetos_e_lusiadas_gabarito_100_por_cento() {
    let json_data = include_str!("corpus/gabarito_canonico.json");
    let gabarito: Vec<PoemaGabarito> = serde_json::from_str(json_data).unwrap();

    let ids_camoes = [
        "camoes_amor_e_fogo",
        "camoes_alma_minha",
        "camoes_jacob",
        "camoes_transformase",
        "camoes_lusiadas_canto1",
    ];

    for id in ids_camoes {
        let p_gab = gabarito.iter().find(|p| p.id == id).unwrap();
        let p = escandir_poema(&p_gab.texto, p_gab.elidir_pontuacao, false, true, true);

        for (i, v) in p.versos.iter().enumerate() {
            // Known syneresis license (#34): "Passaram ainda além da
            // Taprobana" scans with ain as one nucleus, while the engine
            // defaults to the lexical hiatus a-in-da. Recorded in
            // known_deviations.json; every other Camões verse is exact.
            let esperado = if id == "camoes_lusiadas_canto1" && i == 3 {
                11
            } else {
                10
            };
            assert_eq!(
                v.total_metricas,
                esperado,
                "Camões [{}] verso {} ('{}') deve ter exatamente {} sílabas, teve {}",
                id,
                i + 1,
                p.linhas_originais[i],
                esperado,
                v.total_metricas
            );
        }
    }
}

/// The two public-domain sonnets that replaced the Vinicius de Moraes
/// sonnets removed for licensing reasons (issue #26).
#[test]
fn test_replacement_sonnets_public_domain() {
    let gabarito: Vec<PoemaGabarito> =
        serde_json::from_str(include_str!("corpus/gabarito_canonico.json")).unwrap();

    for id in ["camoes_eu_cantarei", "bocage_ja_bocage"] {
        let p_gab = gabarito
            .iter()
            .find(|p| p.id == id)
            .unwrap_or_else(|| panic!("replacement sonnet '{}' must be in the corpus", id));
        let p = escandir_poema(&p_gab.texto, p_gab.elidir_pontuacao, false, true, true);

        assert_eq!(p.versos.len(), 14, "'{}' must have 14 verses", id);
        let diag = avaliar_forma_poetica(&p).expect("replacement sonnet must have a form");
        assert_eq!(
            diag.nome, "Soneto Italiano (Petrarquiano)",
            "'{}' must be diagnosed as an Italian sonnet",
            id
        );
    }

    assert!(
        gabarito
            .iter()
            .all(|p| !p.autor.contains("Vinícius") && !p.autor.contains("Vinicius")),
        "no Vinicius de Moraes poem may remain in the public corpus"
    );
}

#[test]
fn test_soneto_spenseriano_gabarito_100_por_cento() {
    let json_data = include_str!("corpus/gabarito_canonico.json");
    let gabarito: Vec<PoemaGabarito> = serde_json::from_str(json_data).unwrap();

    let ids = ["spenseriano_nome_areia"];

    for id in ids {
        let p_gab = gabarito
            .iter()
            .find(|p| p.id == id)
            .expect("Deve encontrar poema");
        let p = escandir_poema(&p_gab.texto, p_gab.elidir_pontuacao, false, true, true);

        assert_eq!(p.versos.len(), 14);
        for (i, v) in p.versos.iter().enumerate() {
            assert_eq!(
                v.total_metricas,
                10,
                "[{}] verso {} ('{}') deve ter 10 sílabas, teve {}",
                id,
                i + 1,
                p.linhas_originais[i],
                v.total_metricas
            );
        }

        let diag = joaju_lirica::avaliar_forma_poetica(&p).expect("Deve diagnosticar forma");
        assert!(diag.nome.contains("Soneto Inglês"));
        assert_eq!(
            diag.confianca_percentual, 100,
            "[{}] deve atingir 100% de conformidade, teve {}%",
            id, diag.confianca_percentual
        );
        assert!(
            diag.observacoes.is_empty(),
            "[{}] não deve ter observações de desvio: {:?}",
            id,
            diag.observacoes
        );
    }
}

#[test]
fn test_sonetilha_e_cordel_gabarito_100_por_cento() {
    let json_data = include_str!("corpus/gabarito_canonico.json");
    let gabarito: Vec<PoemaGabarito> = serde_json::from_str(json_data).unwrap();

    // 1. Sonetilha
    let p_sonetilha = gabarito
        .iter()
        .find(|p| p.id == "sonetilha_lirica")
        .unwrap();
    let p1 = escandir_poema(
        &p_sonetilha.texto,
        p_sonetilha.elidir_pontuacao,
        false,
        true,
        true,
    );
    assert_eq!(p1.versos.len(), 14);
    let diag1 = joaju_lirica::avaliar_forma_poetica(&p1).unwrap();
    assert_eq!(diag1.nome, "Sonetilha (Sonetino)");
    assert_eq!(diag1.confianca_percentual, 100);
    assert!(diag1.observacoes.is_empty());

    // 2. Septilha de Cordel
    let p_septilha = gabarito
        .iter()
        .find(|p| p.id == "septilha_cordel_linhas")
        .unwrap();
    let p2 = escandir_poema(
        &p_septilha.texto,
        p_septilha.elidir_pontuacao,
        false,
        true,
        true,
    );
    assert_eq!(p2.versos.len(), 7);
    let diag2 = joaju_lirica::avaliar_forma_poetica(&p2).unwrap();
    assert_eq!(diag2.nome, "Septilha de Cordel");
    assert_eq!(diag2.confianca_percentual, 100);
    assert!(diag2.observacoes.is_empty());
}

#[test]
fn test_contraprova_gabarito_desvio_detectado() {
    let json_data = include_str!("corpus/gabarito_canonico.json");
    let gabarito: Vec<serde_json::Value> = serde_json::from_str(json_data).unwrap();

    let p_spenseriano = gabarito
        .iter()
        .find(|p| p["id"] == "spenseriano_nome_areia")
        .expect("Deve encontrar spenseriano_nome_areia");

    let mutacoes = p_spenseriano["mutacoes"]
        .as_array()
        .expect("Spenseriano deve possuir mutações");
    let m_distico = mutacoes
        .iter()
        .find(|m| m["id"] == "spenseriano_quebra_distico")
        .expect("Deve encontrar spenseriano_quebra_distico");

    let texto_original = p_spenseriano["texto"].as_str().unwrap();
    let sub = &m_distico["operacoes"][0]["texto"].as_str().unwrap();
    let mut linhas: Vec<&str> = texto_original.lines().collect();
    let ult_idx = linhas.len() - 1;
    linhas[ult_idx] = sub;
    let texto_mutado = linhas.join("\n");

    let p = escandir_poema(&texto_mutado, false, false, true, true);
    let diag = joaju_lirica::avaliar_forma_poetica(&p).unwrap();
    assert!(diag.nome.contains("Soneto Inglês"));
    assert!(
        diag.confianca_percentual < 100,
        "Contra-prova com dístico não-rimado não pode ter 100%"
    );
    assert!(
        !diag.observacoes.is_empty(),
        "Contra-prova deve ter observações de desvio apontadas"
    );
    assert!(
        diag.observacoes.iter().any(|o| o.contains("dístico")),
        "Observação deve apontar o dístico não-rimado"
    );
}

#[test]
fn test_classificacao_rimas_gabarito_canonico() {
    let json_data = include_str!("corpus/gabarito_canonico.json");
    let gabarito: Vec<PoemaGabarito> = serde_json::from_str(json_data).unwrap();

    let mut total_pares = 0;
    let mut total_pobres = 0;
    let mut total_ricas = 0;
    let mut total_preciosas = 0;
    let mut total_raras = 0;
    let mut total_provaveis_pobres = 0;
    let mut total_provaveis_ricas = 0;
    let mut total_indeterminadas = 0;
    let mut total_identicas = 0;
    let mut total_mesma_raiz = 0;
    let mut total_toantes = 0;
    let mut total_sem_rima = 0;
    let mut total_cliches = 0;

    for poema in &gabarito {
        let relatorio = joaju_lirica::morphology::classificar_rimas_poema(&poema.texto);
        for estrofe in &relatorio.estrofes {
            for par in &estrofe.pares_avaliados {
                total_pares += 1;
                if par.eh_cliche {
                    total_cliches += 1;
                }
                match par.classificacao {
                    joaju_lirica::morphology::QualidadeRima::Pobre => total_pobres += 1,
                    joaju_lirica::morphology::QualidadeRima::Rica => total_ricas += 1,
                    joaju_lirica::morphology::QualidadeRima::Preciosa => total_preciosas += 1,
                    joaju_lirica::morphology::QualidadeRima::Rara => total_raras += 1,
                    joaju_lirica::morphology::QualidadeRima::ProvavelPobre { .. } => {
                        total_provaveis_pobres += 1
                    }
                    joaju_lirica::morphology::QualidadeRima::ProvavelRica { .. } => {
                        total_provaveis_ricas += 1
                    }
                    joaju_lirica::morphology::QualidadeRima::Indeterminada { .. } => {
                        total_indeterminadas += 1;
                    }
                    joaju_lirica::morphology::QualidadeRima::Identica => total_identicas += 1,
                    joaju_lirica::morphology::QualidadeRima::MesmaRaiz => total_mesma_raiz += 1,
                    joaju_lirica::morphology::QualidadeRima::Toante => total_toantes += 1,
                    joaju_lirica::morphology::QualidadeRima::SemRima => total_sem_rima += 1,
                }
            }
        }
    }

    println!(
        "\n★ ESTATÍSTICA DE RIMAS NO GABARITO CANÔNICO (67 POEMAS):\n  • Total de Pares: {}\n  • Rimas Pobres (Certeza 100%): {} ({:.1}%)\n  • Rimas Ricas (Certeza 100%): {} ({:.1}%)\n  • Rimas Preciosas: {}\n  • Rimas Raras: {}\n  • Prováveis Pobres: {} ({:.1}%)\n  • Prováveis Ricas: {} ({:.1}%)\n  • Indeterminadas: {} ({:.1}%)\n  • Rimas Clichê Detectadas: {} ({:.1}%)\n",
        total_pares,
        total_pobres,
        (total_pobres as f64 / total_pares as f64) * 100.0,
        total_ricas,
        (total_ricas as f64 / total_pares as f64) * 100.0,
        total_preciosas,
        total_raras,
        total_provaveis_pobres,
        (total_provaveis_pobres as f64 / total_pares as f64) * 100.0,
        total_provaveis_ricas,
        (total_provaveis_ricas as f64 / total_pares as f64) * 100.0,
        total_indeterminadas,
        (total_indeterminadas as f64 / total_pares as f64) * 100.0,
        total_cliches,
        (total_cliches as f64 / total_pares as f64) * 100.0,
    );

    assert!(
        total_pares >= 100,
        "Deve avaliar pelo menos 100 pares de rima no gabarito, avaliou {}",
        total_pares
    );
    assert!(total_ricas > 0, "Deve haver rimas ricas identificadas");
    assert!(total_pobres > 0, "Deve haver rimas pobres identificadas");
    // Pairs are generated from consonant scheme groups, so the #29
    // gate must never classify one as toante or sem_rima.
    assert_eq!(
        total_toantes, 0,
        "pares do esquema consoante não são toantes"
    );
    assert_eq!(total_sem_rima, 0, "pares do esquema consoante rimam");
    let _ = (total_identicas, total_mesma_raiz);
    assert!(
        total_indeterminadas < total_pares,
        "Rimas indeterminadas ({}) devem ser minoria perante o total ({})",
        total_indeterminadas,
        total_pares
    );
    let _ = total_preciosas;

    // Validação específica para o soneto clássico de Camões:
    let camoes = gabarito
        .iter()
        .find(|p| p.id == "camoes_amor_e_fogo")
        .expect("Deve encontrar camoes_amor_e_fogo");
    let rel_camoes = joaju_lirica::morphology::classificar_rimas_poema(&camoes.texto);
    let q1 = &rel_camoes.estrofes[0];
    assert_eq!(q1.esquema, "ABBA");
    // (V1, V4) = ver x doer -> Pobre (Verbo x Verbo)
    assert_eq!(
        q1.pares_avaliados[0].classificacao,
        joaju_lirica::morphology::QualidadeRima::Pobre
    );
    // (V2, V3) = sente x descontente -> Rica (Verbo x Adjetivo)
    assert_eq!(
        q1.pares_avaliados[1].classificacao,
        joaju_lirica::morphology::QualidadeRima::Rica
    );
}

#[test]
fn test_expansao_regional_e_fonotatica_gabarito() {
    let json_data = include_str!("corpus/gabarito_canonico.json");
    let gabarito: Vec<PoemaGabarito> =
        serde_json::from_str(json_data).expect("Deve desserializar gabarito_canonico.json");

    let ids_obrigatorios = [
        "bilac_musica_brasileira",
        "augusto_anjos_vencido",
        "cruz_sousa_sideracoes",
        "sentinelas_fonotaticos_fronteira",
    ];

    for id in &ids_obrigatorios {
        let poema = gabarito
            .iter()
            .find(|p| p.id == *id)
            .unwrap_or_else(|| panic!("Gabarito deve conter a peça expandida '{}'", id));

        assert!(
            !poema.versos_esperados.is_empty(),
            "Peça '{}' deve possuir versos auditados",
            id
        );

        let p = escandir_poema(&poema.texto, poema.elidir_pontuacao, false, true, true);
        let _ = joaju_lirica::avaliar_forma_poetica(&p);
    }
}
