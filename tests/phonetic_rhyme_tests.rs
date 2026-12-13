//! Phonetic rhyme endings and per-stanza rhyme scheme (issue #29).
//!
//! The pairs asserted here are the ticket's acceptance examples plus
//! counterexamples: orthographic look-alikes that do not rhyme
//! phonetically must not share a scheme label.

#[cfg(feature = "serde")]
use joaju_lirica::contract::{analisar, AnaliseConfig};
use joaju_lirica::morphology::{avaliar_par_rima, extrair_token_rimante, QualidadeRima};
use joaju_lirica::{
    analisar_esquema_rimas, analisar_esquemas_por_estrofe, extrair_terminacao_rima, relacao_rima,
    rotulo_esquema, RelacaoRima,
};

fn terminacao(palavra: &str) -> String {
    extrair_terminacao_rima(&format!("verso que termina em {palavra}"))
        .unwrap_or_else(|| panic!("no termination extracted for {palavra}"))
}

#[test]
fn phonetic_pairs_from_the_ticket_rhyme() {
    // Intervocalic s = /z/.
    assert_eq!(terminacao("mesa"), "eza");
    assert_eq!(terminacao("mesa"), terminacao("beleza"));
    // Final z = /s/, í = i.
    assert_eq!(terminacao("feliz"), "is");
    assert_eq!(terminacao("feliz"), terminacao("país"));
    // -ez = -ês: final z = /s/, closed ê = e.
    assert_eq!(terminacao("vez"), "es");
    assert_eq!(terminacao("vez"), terminacao("mês"));
    // ss = ç = /s/.
    assert_eq!(terminacao("passo"), "aso");
    assert_eq!(terminacao("passo"), terminacao("braço"));
    // Silent u of qu never enters the termination.
    assert_eq!(terminacao("quente"), "ente");
    assert_eq!(terminacao("quente"), terminacao("mente"));
    assert_eq!(relacao_rima("quente", "mente"), RelacaoRima::Consoante);
}

#[test]
fn vowel_openness_is_preserved() {
    // ó (open) != ô (closed): avó and avô do not rhyme, not even toante.
    assert_eq!(terminacao("avó"), "ó");
    assert_eq!(terminacao("avô"), "o");
    assert_ne!(terminacao("avó"), terminacao("avô"));
    assert_eq!(relacao_rima("avó", "avô"), RelacaoRima::SemRima);
    // Same openness contrast for e: pé != quê, but fé = pé, vê = quê.
    assert_ne!(terminacao("pé"), terminacao("quê"));
    assert_eq!(terminacao("fé"), terminacao("pé"));
    assert_eq!(terminacao("vê"), terminacao("quê"));
    // Nasal é closes: também rhymes with bem.
    assert_eq!(terminacao("também"), terminacao("bem"));
}

#[test]
fn orthographic_lookalikes_do_not_share_a_label() {
    // Intervocalic s (/z/) vs ç (/s/): mesa does not rhyme with peça.
    assert_ne!(terminacao("mesa"), terminacao("peça"));
    assert_ne!(terminacao("casa"), terminacao("caça"));
    // amor/casa: no rhyme at all, not even assonant.
    assert_eq!(relacao_rima("amor", "casa"), RelacaoRima::SemRima);

    let linhas: Vec<String> = ["minha avó", "meu avô", "tanto amor", "uma casa"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let (_infos, esquema) = analisar_esquema_rimas(&linhas);
    assert_eq!(esquema.as_deref(), Some("ABCD"));
}

#[test]
fn soft_c_and_g_merge_phonetically() {
    assert_eq!(terminacao("doce"), terminacao("posse"));
    assert_eq!(terminacao("foge"), terminacao("hoje"));
    // gu before e is hard /g/ with silent u; g before e is /ʒ/.
    assert_eq!(terminacao("segue"), terminacao("pegue"));
    assert_eq!(terminacao("rege"), terminacao("protege"));
    assert_ne!(terminacao("segue"), terminacao("rege"));
    assert_eq!(terminacao("nasce"), terminacao("passe"));
}

#[test]
fn scheme_labels_never_saturate_at_z() {
    assert_eq!(rotulo_esquema(0), "A");
    assert_eq!(rotulo_esquema(25), "Z");
    assert_eq!(rotulo_esquema(26), "AA");
    assert_eq!(rotulo_esquema(27), "AB");
    assert_eq!(rotulo_esquema(51), "AZ");
    assert_eq!(rotulo_esquema(52), "BA");

    // 28 verses with pairwise distinct terminations: the 27th and 28th
    // get AA and AB instead of saturating on Z.
    let finais = [
        "mesa",
        "feliz",
        "vez",
        "passo",
        "quente",
        "avó",
        "avô",
        "amor",
        "casa",
        "vento",
        "estrela",
        "coração",
        "mar",
        "sol",
        "lua",
        "rio",
        "luz",
        "canto",
        "noite",
        "dia",
        "ouro",
        "prata",
        "terra",
        "céu",
        "fogo",
        "água",
        "pedra",
        "livro",
    ];
    let linhas: Vec<String> = finais.iter().map(|w| format!("verso {w}")).collect();
    let (infos, _esquema) = analisar_esquema_rimas(&linhas);
    let rotulos: Vec<&str> = infos
        .iter()
        .map(|i| i.as_ref().expect("termination").letra.as_str())
        .collect();
    let mut unicos = rotulos.clone();
    unicos.sort_unstable();
    unicos.dedup();
    assert_eq!(
        unicos.len(),
        rotulos.len(),
        "labels must not repeat: {rotulos:?}"
    );
    assert_eq!(rotulos[25], "Z");
    assert_eq!(rotulos[26], "AA");
    assert_eq!(rotulos[27], "AB");
}

#[test]
fn verse_without_termination_keeps_its_position() {
    let linhas: Vec<String> = vec![
        "canta na mesa".to_string(),
        "12345".to_string(),
        "canta a beleza".to_string(),
        "tanto amor".to_string(),
    ];
    let (infos, esquema) = analisar_esquema_rimas(&linhas);
    // The digit verse occupies position 2 as `-`; mesa/beleza still
    // share A and amor is B, unshifted.
    assert_eq!(esquema.as_deref(), Some("A-AB"));
    assert!(infos[1].is_none());
    assert_eq!(infos[2].as_ref().unwrap().letra, "A");
    assert_eq!(infos[3].as_ref().unwrap().letra, "B");
}

#[test]
fn scheme_restarts_per_stanza_and_assonant_scheme_is_detectable() {
    let estrofes = vec![
        vec![
            "canta na mesa".to_string(),
            "sopra o vento".to_string(),
            "canta a beleza".to_string(),
            "calma o tempo".to_string(),
        ],
        vec![
            "tanto amor".to_string(),
            "minha avó".to_string(),
            "tanta dor".to_string(),
            "meu avô".to_string(),
        ],
    ];
    let esquemas = analisar_esquemas_por_estrofe(&estrofes);
    // Consonant: mesa/beleza rhyme; vento/tempo do not.
    assert_eq!(esquemas[0].esquema, "ABAC");
    // Assonant: vento/tempo share the vowel sequence eo.
    assert_eq!(esquemas[0].esquema_assonante, "ABAB");
    // Labels restart in the second stanza; amor/dor rhyme, avó/avô do not.
    assert_eq!(esquemas[1].esquema, "ABAC");
    // Assonant: amor/dor/avô share closed o; avó (open ó) stands apart.
    assert_eq!(esquemas[1].esquema_assonante, "ABAA");
}

#[test]
fn quality_is_only_evaluated_for_rhyming_pairs() {
    let amor = extrair_token_rimante("tanto amor", 1);
    let casa = extrair_token_rimante("uma casa", 2);
    let (qualidade, _) = avaliar_par_rima(&amor, &casa);
    assert_eq!(
        qualidade,
        QualidadeRima::SemRima,
        "amor/casa must not classify as pobre/rica"
    );

    // Assonant-only pair: explicit toante, no pobre/rica verdict.
    let vento = extrair_token_rimante("sopra o vento", 1);
    let tempo = extrair_token_rimante("calma o tempo", 2);
    let (qualidade, _) = avaliar_par_rima(&vento, &tempo);
    assert_eq!(qualidade, QualidadeRima::Toante);
}

#[test]
fn identical_and_same_root_rhymes_are_explicit() {
    let amor1 = extrair_token_rimante("tanto amor", 1);
    let amor2 = extrair_token_rimante("outro amor", 2);
    let (qualidade, _) = avaliar_par_rima(&amor1, &amor2);
    assert_eq!(qualidade, QualidadeRima::Identica);

    let desamor = extrair_token_rimante("tanto desamor", 1);
    let (qualidade, _) = avaliar_par_rima(&desamor, &amor1);
    assert_eq!(qualidade, QualidadeRima::MesmaRaiz);

    let encanto = extrair_token_rimante("um encanto", 1);
    let canto = extrair_token_rimante("um canto", 2);
    let (qualidade, _) = avaliar_par_rima(&encanto, &canto);
    assert_eq!(qualidade, QualidadeRima::MesmaRaiz);

    // Accidental containment is not same-root: casa/asa stays a plain
    // rhyme quality evaluation.
    let casa = extrair_token_rimante("uma casa", 1);
    let asa = extrair_token_rimante("uma asa", 2);
    let (qualidade, _) = avaliar_par_rima(&casa, &asa);
    assert_ne!(qualidade, QualidadeRima::MesmaRaiz);
    assert_ne!(qualidade, QualidadeRima::Identica);
}

#[cfg(feature = "serde")]
#[test]
fn contract_schema_1_1_per_stanza_and_assonant_fields() {
    let texto = "canta na mesa\nsopra o vento\ncanta a beleza\ncalma o tempo\n\n\
                 tanto amor\nminha avó\ntanta dor\nmeu avô";
    let analise = analisar(texto, &AnaliseConfig::default()).unwrap();
    assert_eq!(analise.schema_version, "1.2");
    // Overall scheme keeps its semantics: labels continuous across
    // stanzas (mesa/beleza A, vento B, tempo C, amor/dor D, avó E, avô F).
    assert_eq!(analise.esquema_rima.as_deref(), Some("ABACDEDF"));
    // Per-stanza schemes restart at A.
    assert_eq!(analise.esquema_rima_por_estrofe, vec!["ABAC", "ABAC"]);
    assert_eq!(analise.esquema_assonante_por_estrofe, vec!["ABAB", "ABAA"]);
    assert_eq!(analise.estrofes[1].esquema_rima.as_deref(), Some("ABAC"));
    // Per-verse labels: overall vs stanza vs assonant.
    let rima = analise.versos[6].rima.as_ref().unwrap(); // tanta dor
    assert_eq!(rima.letra, "D");
    assert_eq!(rima.letra_estrofe, "A");
    assert_eq!(rima.letra_assonante, "A");
    assert_eq!(rima.terminacao, "-or");
    let avo = analise.versos[5].rima.as_ref().unwrap();
    let avo2 = analise.versos[7].rima.as_ref().unwrap();
    assert_eq!(avo.terminacao, "-ó");
    assert_eq!(avo2.terminacao, "-o");
    assert_ne!(avo.letra, avo2.letra);
}

#[cfg(feature = "serde")]
#[test]
fn contract_quality_codes_and_epistemic_grades() {
    // Identical rhyme inside a stanza: code identica, grade confirmada.
    let texto = "tanto amor\noutro amor";
    let analise = analisar(texto, &AnaliseConfig::default()).unwrap();
    let par = &analise.rimas.pares[0];
    assert_eq!(par.qualidade.codigo, "identica");
    assert_eq!(par.qualidade.grau, "confirmada");

    // Same-root: code mesma_raiz, grade provavel (heuristic).
    let texto = "tanto desamor\noutro amor";
    let analise = analisar(texto, &AnaliseConfig::default()).unwrap();
    let par = &analise.rimas.pares[0];
    assert_eq!(par.qualidade.codigo, "mesma_raiz");
    assert_eq!(par.qualidade.grau, "provavel");
}

#[cfg(feature = "serde")]
#[test]
fn toante_purity_label_when_only_assonant_rhyme() {
    let texto = "sopra o vento\ncalma o tempo";
    let analise = analisar(texto, &AnaliseConfig::default()).unwrap();
    let avaliacao = analise.rimas.avaliacao.unwrap();
    assert_eq!(avaliacao.pureza_acustica, "Toante (Assonante)");
    assert_eq!(avaliacao.percentual_rimado, 0);
}
