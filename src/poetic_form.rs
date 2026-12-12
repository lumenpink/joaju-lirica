//! Poetic forms evaluation, structural pattern matching, and fuzzy adherence scoring.

use crate::block::Poema;

/// Structural diagnosis and adherence score for a poetic form.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DiagnosticoForma {
    /// Form name (e.g. "Décima Espinela", "Soneto Italiano (Petrarquiano)").
    pub nome: String,
    /// Percentage score of structural and metric adherence (0 to 100).
    pub confianca_percentual: u8,
    /// Explanatory description of the poetic form.
    pub descricao: String,
    /// Canonical metric pattern expected.
    pub padrao_esperado: String,
    /// Detected stanza and verse layout (e.g. "4 + 4 + 3 + 3 versos").
    pub estrutura_detectada: String,
    /// Detailed observations and diagnostic deviations found.
    pub observacoes: Vec<String>,
}

/// Evaluates a poem against classical forms and returns the best matching diagnostic.
pub fn avaliar_forma_poetica(poema: &Poema) -> Option<DiagnosticoForma> {
    let total_versos = poema.versos.len();
    if total_versos == 0 {
        return None;
    }

    let esquema = poema.esquema_rima.clone().unwrap_or_default();
    let num_estrofes = poema.estrofes.len();
    let estrofes_layout: Vec<usize> = if num_estrofes > 0 {
        poema.estrofes.iter().map(|e| e.versos.len()).collect()
    } else {
        vec![total_versos]
    };
    let layout_str = estrofes_layout
        .iter()
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join(" + ")
        + &format!(" = {} versos", total_versos);

    let mut candidatos: Vec<DiagnosticoForma> = Vec::new();

    // 1. Décima Espinela (10 versos, Heptassílabo ou Decassílabo, ABBAACCDDC)
    if let Some(diag) = avaliar_decima_espinela(poema, &esquema, &estrofes_layout, &layout_str) {
        candidatos.push(diag);
    }

    // 2. Soneto Italiano / Petrarquiano (14 versos, 4+4+3+3, Decassílabo ou Alexandrino)
    if let Some(diag) = avaliar_soneto_italiano(poema, &esquema, &estrofes_layout, &layout_str) {
        candidatos.push(diag);
    }

    // 3. Soneto Inglês / Shakespeariano (14 versos, 4+4+4+2, Decassílabo, ABAB CDCD EFEF GG)
    if let Some(diag) = avaliar_soneto_ingles(poema, &esquema, &estrofes_layout, &layout_str) {
        candidatos.push(diag);
    }

    // 4. Martelo Agalopado (10 versos, Decassílabos com 3,6,10)
    if let Some(diag) = avaliar_martelo_agalopado(poema, &esquema, &estrofes_layout, &layout_str) {
        candidatos.push(diag);
    }

    // 5. Oitava Camoniana / Rima Real (8 versos, Decassílabo, ABABABCC)
    if let Some(diag) = avaliar_oitava_camoniana(poema, &esquema, &estrofes_layout, &layout_str) {
        candidatos.push(diag);
    }

    // 6. Sextilha de Cordel (6 versos, Heptassílabo)
    if let Some(diag) = avaliar_sextilha(poema, &esquema, &estrofes_layout, &layout_str) {
        candidatos.push(diag);
    }

    // 7. Quadra / Trova (4 versos, Heptassílabo)
    if let Some(diag) = avaliar_quadra_trova(poema, &esquema, &estrofes_layout, &layout_str) {
        candidatos.push(diag);
    }

    // 8. Haicai (3 versos, 5-7-5)
    if let Some(diag) = avaliar_haicai(poema, &estrofes_layout, &layout_str) {
        candidatos.push(diag);
    }

    // 9. Sonetilha / Sonetino (14 versos em Redondilha Maior ou Menor)
    if let Some(diag) = avaliar_sonetilha(poema, &esquema, &estrofes_layout, &layout_str) {
        candidatos.push(diag);
    }

    // 10. Septilha de Cordel (7 versos em Redondilha Maior)
    if let Some(diag) = avaliar_septilha(poema, &esquema, &estrofes_layout, &layout_str) {
        candidatos.push(diag);
    }

    // Retorna o candidato com maior confiança
    candidatos
        .into_iter()
        .max_by_key(|c| c.confianca_percentual)
}

fn avaliar_decima_espinela(
    poema: &Poema,
    esquema: &str,
    estrofes_layout: &[usize],
    layout_str: &str,
) -> Option<DiagnosticoForma> {
    let total = poema.versos.len();
    // Relevante se tiver entre 8 e 12 versos ou esquema começar com ABBAA
    if !(8..=12).contains(&total) {
        return None;
    }

    let mut score: f32 = 0.0;
    let mut obs = Vec::new();

    // 1. Contagem de versos (peso 35%)
    if total == 10 {
        score += 35.0;
    } else {
        score += 35.0 * (1.0 - (total as f32 - 10.0).abs() / 10.0).max(0.0);
        obs.push(format!("Possui {} versos em vez dos 10 exigidos.", total));
    }

    // Estrofes: Espinela canônica é estrofe única de 10 ou 4+6
    if estrofes_layout.len() == 1 || estrofes_layout == [4, 6] {
        // bônus estrutural
    } else if estrofes_layout.len() > 1 {
        obs.push(format!("Estrutura dividida em {} estrofes (o padrão clássico de Espinel é estrofe contínua de 10 com cesura no 4º verso).", estrofes_layout.len()));
    }

    // 2. Métrica (peso 35%): Redondilha Maior (7s) ou Decassílabo (10s)
    let heptassilabos = poema
        .versos
        .iter()
        .filter(|v| v.total_metricas == 7)
        .count();
    let decassilabos = poema
        .versos
        .iter()
        .filter(|v| v.total_metricas == 10)
        .count();
    let alvo_metro = if heptassilabos >= decassilabos { 7 } else { 10 };
    let nome_metro = if alvo_metro == 7 {
        "Redondilha Maior (7 sílabas)"
    } else {
        "Decassílabo (10 sílabas)"
    };

    let conformes = poema
        .versos
        .iter()
        .filter(|v| v.total_metricas == alvo_metro)
        .count();
    score += 35.0 * (conformes as f32 / total as f32);

    for (idx, v) in poema.versos.iter().enumerate() {
        if v.total_metricas != alvo_metro {
            obs.push(format!(
                "Verso {} possui {} sílabas métricas em vez de {}.",
                idx + 1,
                v.total_metricas,
                alvo_metro
            ));
        }
    }

    // 3. Rima (peso 30%): ABBAACCDDC
    let rima_alvo = "ABBAACCDDC";
    let match_rimas = comparar_esquemas(esquema, rima_alvo);
    score += 30.0 * match_rimas;

    if match_rimas < 0.95 {
        obs.push(format!(
            "Esquema de rimas '{}' difere do padrão espineliano estrito 'ABBAACCDDC'.",
            esquema
        ));
    }

    let final_score = score.round().clamp(0.0, 100.0) as u8;
    if final_score >= 40 {
        Some(DiagnosticoForma {
            nome: "Décima Espinela".to_string(),
            confianca_percentual: final_score,
            descricao: format!("Forma estrófica clássica criada por Vicente Espinel (1591), composta por 10 versos em {} com rimas estritas ABBAACCDDC e pausa obrigatória no 4º verso.", nome_metro),
            padrao_esperado: format!("10 versos em {} | Rimas ABBAACCDDC", nome_metro),
            estrutura_detectada: layout_str.to_string(),
            observacoes: obs,
        })
    } else {
        None
    }
}

fn avaliar_soneto_italiano(
    poema: &Poema,
    esquema: &str,
    estrofes_layout: &[usize],
    layout_str: &str,
) -> Option<DiagnosticoForma> {
    let total = poema.versos.len();
    if !(11..=16).contains(&total) {
        return None;
    }

    let mut score: f32 = 0.0;
    let mut obs = Vec::new();

    // 1. Contagem e Estrofes (peso 35%)
    if total == 14 {
        score += 20.0;
    } else {
        score += 20.0 * (1.0 - (total as f32 - 14.0).abs() / 14.0).max(0.0);
        obs.push(format!("Possui {} versos em vez dos 14 canônicos.", total));
    }

    if estrofes_layout == [4, 4, 3, 3] {
        score += 15.0;
    } else if estrofes_layout.len() == 1 {
        score += 7.0;
        obs.push("Versos agrupados em bloco único sem separação por linhas em branco em quartetos e tercetos.".to_string());
    } else {
        score += 5.0;
        obs.push(format!("Divisão estrófica ({}) desvia do padrão 4 + 4 + 3 + 3 (dois quartetos e dois tercetos).", layout_str));
    }

    // 2. Métrica (peso 35%): Decassílabos (10s) ou Alexandrinos (12s)
    let decassilabos = poema
        .versos
        .iter()
        .filter(|v| v.total_metricas == 10)
        .count();
    let alexandrinos = poema
        .versos
        .iter()
        .filter(|v| v.total_metricas == 12)
        .count();
    let versos_arte_maior = poema
        .versos
        .iter()
        .filter(|v| v.total_metricas >= 10)
        .count();

    if versos_arte_maior == 0 {
        return None;
    }

    let alvo_metro = if alexandrinos > decassilabos { 12 } else { 10 };
    let nome_metro = if alvo_metro == 12 {
        "Alexandrino (12 sílabas)"
    } else {
        "Decassílabo (10 sílabas)"
    };

    let conformes = poema
        .versos
        .iter()
        .filter(|v| v.total_metricas == alvo_metro)
        .count();
    score += 35.0 * (conformes as f32 / total as f32);

    for (idx, v) in poema.versos.iter().enumerate() {
        if v.total_metricas != alvo_metro {
            obs.push(format!(
                "Verso {} possui {} sílabas métricas em vez de {}.",
                idx + 1,
                v.total_metricas,
                alvo_metro
            ));
        }
    }

    // 3. Rimas (peso 30%): Quadras ABBA ABBA (ou ABAB ABAB) e Tercetos CDC DCD / CDE CDE
    let padroes_soneto = [
        "ABBAABBACDCDCD",
        "ABBAABBACDECDE",
        "ABBAABBACDEDCE",
        "ABBAABBACDEDEC",
        "ABABABABCDCDCD",
        "ABABABABCDECDE",
    ];

    let mut melhor_match: f32 = 0.0;
    for &padrao in &padroes_soneto {
        let m = comparar_esquemas(esquema, padrao);
        if m > melhor_match {
            melhor_match = m;
        }
    }
    score += 30.0 * melhor_match;

    if melhor_match < 0.95 && !esquema.is_empty() {
        obs.push(format!("Esquema de rimas '{}' apresenta variações nos tercetos ou quadras em relação aos modelos clássicos petrarquianos.", esquema));
    }

    let final_score = score.round().clamp(0.0, 100.0) as u8;
    if final_score >= 40 {
        Some(DiagnosticoForma {
            nome: "Soneto Italiano (Petrarquiano)".to_string(),
            confianca_percentual: final_score,
            descricao: format!("Forma lírica suprema introduzida por Francesco Petrarca e consolidada em português por Camões. 14 versos em {} estruturados em dois quartetos e dois tercetos (4+4+3+3).", nome_metro),
            padrao_esperado: format!("14 versos em {} (4+4+3+3) | Rimas ABBA ABBA CDC DCD", nome_metro),
            estrutura_detectada: layout_str.to_string(),
            observacoes: obs,
        })
    } else {
        None
    }
}

fn avaliar_soneto_ingles(
    poema: &Poema,
    esquema: &str,
    estrofes_layout: &[usize],
    layout_str: &str,
) -> Option<DiagnosticoForma> {
    let total = poema.versos.len();
    if !(11..=16).contains(&total) {
        return None;
    }

    let decassilabos = poema
        .versos
        .iter()
        .filter(|v| v.total_metricas == 10)
        .count();
    let versos_arte_maior = poema
        .versos
        .iter()
        .filter(|v| v.total_metricas >= 10)
        .count();
    if versos_arte_maior == 0 {
        return None;
    }

    let mut score: f32 = 0.0;
    let mut obs = Vec::new();

    // 1. Contagem e Estrofes (peso 35%)
    if total == 14 {
        score += 20.0;
    } else {
        score += 20.0 * (1.0 - (total as f32 - 14.0).abs() / 14.0).max(0.0);
        obs.push(format!(
            "Possui {} versos em vez dos 14 exigidos para o soneto.",
            total
        ));
    }

    if estrofes_layout == [4, 4, 4, 2] {
        score += 15.0;
    } else if estrofes_layout.len() == 1 {
        score += 7.0;
        obs.push("Versos agrupados em bloco único sem separação por linhas em branco em três quartetos e dístico final.".to_string());
    } else {
        score += 4.0;
        obs.push(format!("Divisão estrófica ({}) desvia do padrão clássico 4 + 4 + 4 + 2 (três quartetos e um dístico de ouro final).", layout_str));
    }

    // 2. Métrica (peso 35%): Decassílabo
    let conformes = decassilabos;
    score += 35.0 * (conformes as f32 / total as f32);

    for (idx, v) in poema.versos.iter().enumerate() {
        if v.total_metricas != 10 {
            obs.push(format!(
                "Verso {} possui {} sílabas métricas em vez de 10.",
                idx + 1,
                v.total_metricas
            ));
        }
    }

    // 3. Rimas (peso 30%): ABAB CDCD EFEF GG ou Spenseriano ABAB BCBC CDCD EE
    let match_shakespeariano = comparar_esquemas(esquema, "ABABCDCDEFEFGG");
    let match_spenseriano = comparar_esquemas(esquema, "ABABBCBCCDCDEE");
    let match_elisabetano_var = comparar_esquemas(esquema, "ABABABABCDCDEE")
        .max(comparar_esquemas(esquema, "ABABCDCDCDCDEE"));

    let eh_spenseriano = match_spenseriano > match_shakespeariano && match_spenseriano >= 0.85;

    let match_final = match_shakespeariano
        .max(match_spenseriano)
        .max(match_elisabetano_var);
    score += 30.0 * match_final;

    if total == 14 && esquema.len() >= 14 {
        let chars: Vec<char> = esquema.chars().collect();
        if chars[12] != chars[13] {
            obs.push("O dístico final (versos 13 e 14) não rima entre si, quebrando o fecho característico do soneto inglês.".to_string());
        }
    }

    if match_final < 0.90 && !esquema.is_empty() {
        obs.push(format!(
            "Esquema de rimas '{}' apresenta variações em relação aos modelos clássicos elisabetanos (ABAB CDCD EFEF GG ou ABAB BCBC CDCD EE).",
            esquema
        ));
    }

    let final_score = score.round().clamp(0.0, 100.0) as u8;
    if final_score >= 40 {
        let (nome, desc, padrao) = if eh_spenseriano {
            (
                "Soneto Inglês (Spenseriano)".to_string(),
                "Soneto elisabetano consagrado por Edmund Spenser: 14 versos decassílabos distribuídos em três quartetos com rimas alternadas entrelaçadas e um dístico de ouro final (4+4+4+2, ABAB BCBC CDCD EE).".to_string(),
                "14 versos decassílabos (4+4+4+2) | Rimas ABAB BCBC CDCD EE".to_string(),
            )
        } else {
            (
                "Soneto Inglês (Shakespeariano)".to_string(),
                "Soneto elisabetano consagrado por William Shakespeare: 14 versos decassílabos distribuídos em três quartetos com rimas alternadas e um dístico de ouro final (4+4+4+2, ABAB CDCD EFEF GG).".to_string(),
                "14 versos decassílabos (4+4+4+2) | Rimas ABAB CDCD EFEF GG".to_string(),
            )
        };

        Some(DiagnosticoForma {
            nome,
            confianca_percentual: final_score,
            descricao: desc,
            padrao_esperado: padrao,
            estrutura_detectada: layout_str.to_string(),
            observacoes: obs,
        })
    } else {
        None
    }
}

fn avaliar_martelo_agalopado(
    poema: &Poema,
    esquema: &str,
    _estrofes_layout: &[usize],
    layout_str: &str,
) -> Option<DiagnosticoForma> {
    let total = poema.versos.len();
    if !(8..=12).contains(&total) {
        return None;
    }

    // A martelo verse is one the pattern classifier actually labels as
    // such (3-6-10 without competing tonics), not any decasyllable whose
    // tonic scheme happens to contain 3, 6 and 10.
    let martelos = poema
        .versos
        .iter()
        .filter(|v| v.classificacao.as_deref() == Some("Decassílabo Martelo"))
        .count();

    if martelos == 0 && !esquema.starts_with("AABB") {
        return None;
    }

    let mut score = 30.0 * (1.0 - (total as f32 - 10.0).abs() / 10.0).max(0.0);
    let mut obs = Vec::new();

    if total != 10 {
        obs.push(format!(
            "Possui {} versos em vez dos 10 exigidos para o martelo agalopado.",
            total
        ));
    }

    score += 40.0 * (martelos as f32 / total as f32);
    for (idx, v) in poema.versos.iter().enumerate() {
        if v.total_metricas != 10 {
            obs.push(format!(
                "Verso {} possui {} sílabas métricas em vez de 10.",
                idx + 1,
                v.total_metricas
            ));
        } else if v.classificacao.as_deref() != Some("Decassílabo Martelo") {
            obs.push(format!(
                "Verso {} não possui as tônicas martelo nas posições 3, 6 e 10.",
                idx + 1
            ));
        }
    }

    let match_rima =
        comparar_esquemas(esquema, "AABBAABBCC").max(comparar_esquemas(esquema, "ABBAACCDDC"));
    score += 30.0 * match_rima;

    if match_rima < 0.95 {
        obs.push(format!(
            "Esquema de rimas '{}' desvia dos padrões tradicionais 'AABBAABBCC' ou 'ABBAACCDDC'.",
            esquema
        ));
    }

    let final_score = score.round().clamp(0.0, 100.0) as u8;
    if final_score >= 50 {
        Some(DiagnosticoForma {
            nome: "Martelo Agalopado".to_string(),
            confianca_percentual: final_score,
            descricao: "Modalidade tradicional do repente nordestino e cordel: décima em decassílabos cantados em ritmo acelerado com acentuações marcadas na 3ª, 6ª e 10ª sílabas métricas.".to_string(),
            padrao_esperado: "10 versos decassílabos martelo (3, 6, 10) | Rimas AABBAABBCC ou ABBAACCDDC".to_string(),
            estrutura_detectada: layout_str.to_string(),
            observacoes: obs,
        })
    } else {
        None
    }
}

fn avaliar_oitava_camoniana(
    poema: &Poema,
    esquema: &str,
    _estrofes_layout: &[usize],
    layout_str: &str,
) -> Option<DiagnosticoForma> {
    let total = poema.versos.len();
    if !(7..=9).contains(&total) {
        return None;
    }

    let mut score = 35.0 * (1.0 - (total as f32 - 8.0).abs() / 8.0).max(0.0);
    let mut obs = Vec::new();

    if total != 8 {
        obs.push(format!(
            "Possui {} versos em vez dos 8 canônicos da oitava camoniana.",
            total
        ));
    }

    let decassilabos = poema
        .versos
        .iter()
        .filter(|v| v.total_metricas == 10)
        .count();
    score += 35.0 * (decassilabos as f32 / total as f32);

    for (idx, v) in poema.versos.iter().enumerate() {
        if v.total_metricas != 10 {
            obs.push(format!(
                "Verso {} possui {} sílabas métricas em vez de 10.",
                idx + 1,
                v.total_metricas
            ));
        }
    }

    let match_rima = comparar_esquemas(esquema, "ABABABCC");
    score += 30.0 * match_rima;

    if match_rima < 0.95 {
        if esquema.len() >= 8 {
            let chars: Vec<char> = esquema.chars().collect();
            if chars[6] != chars[7] {
                obs.push("O dístico final (versos 7 e 8) não rima entre si, quebrando o fecho heroico da oitava.".to_string());
            } else {
                obs.push(format!(
                    "Esquema de rimas '{}' difere do padrão alternado com dístico 'ABABABCC'.",
                    esquema
                ));
            }
        } else {
            obs.push(format!(
                "Esquema de rimas '{}' difere do padrão 'ABABABCC'.",
                esquema
            ));
        }
    }

    let final_score = score.round().clamp(0.0, 100.0) as u8;
    if final_score >= 50 {
        Some(DiagnosticoForma {
            nome: "Oitava Camoniana (Rima Real)".to_string(),
            confianca_percentual: final_score,
            descricao: "A estrofe épica renascentista imortalizada por Camões em 'Os Lusíadas': 8 versos decassílabos heroicos com seis versos alternados e um dístico de fecho (ABABABCC).".to_string(),
            padrao_esperado: "8 versos decassílabos heroicos | Rimas ABABABCC".to_string(),
            estrutura_detectada: layout_str.to_string(),
            observacoes: obs,
        })
    } else {
        None
    }
}

fn avaliar_sextilha(
    poema: &Poema,
    esquema: &str,
    _estrofes_layout: &[usize],
    layout_str: &str,
) -> Option<DiagnosticoForma> {
    let total = poema.versos.len();
    if !(5..=7).contains(&total) {
        return None;
    }

    let mut score = 35.0 * (1.0 - (total as f32 - 6.0).abs() / 6.0).max(0.0);
    let mut obs = Vec::new();

    if total != 6 {
        obs.push(format!(
            "Possui {} versos em vez dos 6 canônicos da sextilha de cordel.",
            total
        ));
    }

    let redondilhas = poema
        .versos
        .iter()
        .filter(|v| v.total_metricas == 7)
        .count();
    score += 35.0 * (redondilhas as f32 / total as f32);

    for (idx, v) in poema.versos.iter().enumerate() {
        if v.total_metricas != 7 {
            obs.push(format!(
                "Verso {} possui {} sílabas métricas em vez das 7 da redondilha maior.",
                idx + 1,
                v.total_metricas
            ));
        }
    }

    // Versos pares rimam (2, 4, 6)
    let match_rima = if esquema.len() >= 6 {
        let chars: Vec<char> = esquema.chars().collect();
        if chars[1] == chars[3] && chars[3] == chars[5] {
            1.0
        } else if chars[1] == chars[3] || chars[3] == chars[5] {
            0.6
        } else {
            0.2
        }
    } else {
        0.3
    };
    score += 30.0 * match_rima;

    if match_rima < 0.95 {
        obs.push(
            "Versos pares (2º, 4º e 6º) não apresentam consonância ou rima mútua perfeita."
                .to_string(),
        );
    }

    let final_score = score.round().clamp(0.0, 100.0) as u8;
    if final_score >= 50 {
        Some(DiagnosticoForma {
            nome: "Sextilha de Cordel".to_string(),
            confianca_percentual: final_score,
            descricao: "Estrutura mestra da poesia popular e literatura de cordel brasileira: 6 versos em Redondilha Maior (7 sílabas) com rima obrigatória nos versos pares (2, 4 e 6).".to_string(),
            padrao_esperado: "6 versos em Redondilha Maior (7s) | Rimas XAXAXA / ABCBDB".to_string(),
            estrutura_detectada: layout_str.to_string(),
            observacoes: obs,
        })
    } else {
        None
    }
}

fn avaliar_quadra_trova(
    poema: &Poema,
    esquema: &str,
    _estrofes_layout: &[usize],
    layout_str: &str,
) -> Option<DiagnosticoForma> {
    let total = poema.versos.len();
    if total != 4 {
        return None;
    }

    let redondilhas = poema
        .versos
        .iter()
        .filter(|v| v.total_metricas == 7)
        .count();
    let mut score: f32 = 40.0;
    score += 35.0 * (redondilhas as f32 / 4.0);
    let match_rima = comparar_esquemas(esquema, "ABCB").max(comparar_esquemas(esquema, "ABAB"));
    score += 25.0 * match_rima;

    let final_score = score.round().clamp(0.0, 100.0) as u8;
    if final_score >= 50 {
        Some(DiagnosticoForma {
            nome: "Quadra / Trova Popular".to_string(),
            confianca_percentual: final_score,
            descricao: "Forma poética fundamental e lírica de quatro versos em Redondilha Maior (7 sílabas métricas), com rimas alternadas ou no segundo e quarto versos.".to_string(),
            padrao_esperado: "4 versos em Redondilha Maior (7s) | Rimas ABCB ou ABAB".to_string(),
            estrutura_detectada: layout_str.to_string(),
            observacoes: Vec::new(),
        })
    } else {
        None
    }
}

fn avaliar_haicai(
    poema: &Poema,
    _estrofes_layout: &[usize],
    layout_str: &str,
) -> Option<DiagnosticoForma> {
    let total = poema.versos.len();
    if total != 3 {
        return None;
    }

    let m1 = poema.versos[0].total_metricas;
    let m2 = poema.versos[1].total_metricas;
    let m3 = poema.versos[2].total_metricas;

    let mut score: f32 = 40.0;
    if m1 == 5 {
        score += 20.0;
    }
    if m2 == 7 {
        score += 20.0;
    }
    if m3 == 5 {
        score += 20.0;
    }

    let final_score = score.round().clamp(0.0, 100.0) as u8;
    if final_score >= 55 {
        Some(DiagnosticoForma {
            nome: "Haicai".to_string(),
            confianca_percentual: final_score,
            descricao: "Forma poética de origem japonesa fixada em três versos de 5, 7 e 5 sílabas métricas (17 sílabas no total), capturando um instante poético da natureza ou sensação pura.".to_string(),
            padrao_esperado: "3 versos (5, 7, 5 sílabas métricas)".to_string(),
            estrutura_detectada: layout_str.to_string(),
            observacoes: Vec::new(),
        })
    } else {
        None
    }
}

fn avaliar_sonetilha(
    poema: &Poema,
    esquema: &str,
    estrofes_layout: &[usize],
    layout_str: &str,
) -> Option<DiagnosticoForma> {
    let total = poema.versos.len();
    if !(12..=16).contains(&total) {
        return None;
    }

    let redondilhas_maiores = poema
        .versos
        .iter()
        .filter(|v| v.total_metricas == 7)
        .count();
    let redondilhas_menores = poema
        .versos
        .iter()
        .filter(|v| v.total_metricas == 5)
        .count();
    let alvo_metro = if redondilhas_menores > redondilhas_maiores {
        5
    } else {
        7
    };
    let conformes = if alvo_metro == 5 {
        redondilhas_menores
    } else {
        redondilhas_maiores
    };

    let versos_arte_maior = poema
        .versos
        .iter()
        .filter(|v| v.total_metricas >= 10)
        .count();
    let redondilhas = poema
        .versos
        .iter()
        .filter(|v| (5..=8).contains(&v.total_metricas))
        .count();

    if redondilhas <= versos_arte_maior {
        return None;
    }

    let nome_metro = if alvo_metro == 5 {
        "Redondilha Menor (5 sílabas)"
    } else {
        "Redondilha Maior (7 sílabas)"
    };

    let mut score: f32 = 0.0;
    let mut obs = Vec::new();

    // 1. Contagem e Estrofes (peso 35%)
    if total == 14 {
        score += 20.0;
    } else {
        score += 20.0 * (1.0 - (total as f32 - 14.0).abs() / 14.0).max(0.0);
        obs.push(format!("Possui {} versos em vez dos 14 exigidos.", total));
    }

    if estrofes_layout == [4, 4, 3, 3] || estrofes_layout == [4, 4, 4, 2] {
        score += 15.0;
    } else if estrofes_layout.len() == 1 {
        score += 7.0;
        obs.push("Versos agrupados em bloco único sem separação por estrofes.".to_string());
    } else {
        score += 5.0;
        obs.push(format!(
            "Divisão estrófica ({}) desvia do padrão clássico de sonetilha (4+4+3+3 ou 4+4+4+2).",
            layout_str
        ));
    }

    // 2. Métrica (peso 35%)
    score += 35.0 * (conformes as f32 / total as f32);
    for (idx, v) in poema.versos.iter().enumerate() {
        if v.total_metricas != alvo_metro {
            obs.push(format!(
                "Verso {} possui {} sílabas métricas em vez de {} ({}).",
                idx + 1,
                v.total_metricas,
                alvo_metro,
                nome_metro
            ));
        }
    }

    // 3. Rimas (peso 30%)
    let padroes_sonetilha = [
        "ABBAABBACDCDCD",
        "ABBAABBACDECDE",
        "ABBAABBACDEDCE",
        "ABBAABBACDEDEC",
        "ABABABABCDCDCD",
        "ABABABABCDECDE",
        "ABABCDCDEFEFEF",
        "ABABCDCDEFEFGG",
    ];

    let mut melhor_match: f32 = 0.0;
    for &padrao in &padroes_sonetilha {
        let m = comparar_esquemas(esquema, padrao);
        if m > melhor_match {
            melhor_match = m;
        }
    }
    score += 30.0 * melhor_match;

    if melhor_match < 0.95 && !esquema.is_empty() {
        obs.push(format!("Esquema de rimas '{}' apresenta variações em relação aos modelos clássicos de sonetilha.", esquema));
    }

    let final_score = score.round().clamp(0.0, 100.0) as u8;
    if final_score >= 40 {
        Some(DiagnosticoForma {
            nome: "Sonetilha (Sonetino)".to_string(),
            confianca_percentual: final_score,
            descricao: format!("Forma lírica fixa correspondente ao soneto composto em versos de arte menor: 14 versos em {} organizados em quartetos e tercetos (4+4+3+3 ou 4+4+4+2).", nome_metro),
            padrao_esperado: format!("14 versos em {} (4+4+3+3 ou 4+4+4+2)", nome_metro),
            estrutura_detectada: layout_str.to_string(),
            observacoes: obs,
        })
    } else {
        None
    }
}

fn avaliar_septilha(
    poema: &Poema,
    esquema: &str,
    _estrofes_layout: &[usize],
    layout_str: &str,
) -> Option<DiagnosticoForma> {
    let total = poema.versos.len();
    if !(6..=8).contains(&total) {
        return None;
    }

    let mut score = 35.0 * (1.0 - (total as f32 - 7.0).abs() / 7.0).max(0.0);
    let mut obs = Vec::new();

    if total != 7 {
        obs.push(format!(
            "Possui {} versos em vez dos 7 exigidos para a septilha.",
            total
        ));
    }

    let redondilhas = poema
        .versos
        .iter()
        .filter(|v| v.total_metricas == 7)
        .count();
    score += 35.0 * (redondilhas as f32 / total as f32);

    for (idx, v) in poema.versos.iter().enumerate() {
        if v.total_metricas != 7 {
            obs.push(format!(
                "Verso {} possui {} sílabas métricas em vez de 7 (Redondilha Maior).",
                idx + 1,
                v.total_metricas
            ));
        }
    }

    // Rimas da Septilha clássica de cordel:
    // Padrão canônico: versos 2, 4 e 7 rimam entre si (A); versos 5 e 6 rimam entre si (B) -> XAXABBA
    let match_rima = if esquema.len() >= 7 {
        let chars: Vec<char> = esquema.chars().collect();
        let pares_2_4_7 = chars[1] == chars[3] && chars[3] == chars[6];
        let emparelhados_5_6 = chars[4] == chars[5];

        if pares_2_4_7 && emparelhados_5_6 {
            1.0
        } else if (chars[1] == chars[3] && chars[3] == chars[6])
            || (chars[1] == chars[3] && emparelhados_5_6)
        {
            0.75
        } else if chars[1] == chars[3] || emparelhados_5_6 {
            0.5
        } else {
            0.2
        }
    } else {
        0.3
    };

    if match_rima < 1.0 && !esquema.is_empty() {
        obs.push(format!(
            "Esquema de rimas '{}' desvia da septilha clássica de cordel (versos 2, 4 e 7 rimam entre si, com versos 5 e 6 emparelhados).",
            esquema
        ));
    }

    score += 30.0 * match_rima;

    let final_score = score.round().clamp(0.0, 100.0) as u8;
    if final_score >= 50 {
        Some(DiagnosticoForma {
            nome: "Septilha de Cordel".to_string(),
            confianca_percentual: final_score,
            descricao: "Modalidade consagrada da literatura de cordel e repente: estrofe de 7 versos em Redondilha Maior (7 sílabas) com rimas nos versos pares 2, 4 e 7, e rima emparelhada nos versos 5 e 6 (XAXABBA).".to_string(),
            padrao_esperado: "7 versos em Redondilha Maior (7s) | Rimas XAXABBA (2, 4, 7 e 5-6)".to_string(),
            estrutura_detectada: layout_str.to_string(),
            observacoes: obs,
        })
    } else {
        None
    }
}

/// Compares two rhyme scheme strings and returns a similarity factor between 0.0 and 1.0.
fn comparar_esquemas(esquema: &str, padrao: &str) -> f32 {
    if esquema.is_empty() || padrao.is_empty() {
        return 0.0;
    }

    let min_len = esquema.len().min(padrao.len());
    let max_len = esquema.len().max(padrao.len());

    let mut matches = 0;
    let s_chars: Vec<char> = esquema.chars().collect();
    let p_chars: Vec<char> = padrao.chars().collect();

    for i in 0..min_len {
        if s_chars[i] == p_chars[i] {
            matches += 1;
        }
    }

    (matches as f32 / max_len as f32).clamp(0.0, 1.0)
}

/// Fraction (0.0..=1.0) of verse pairs whose rhyme-equality relation in
/// `esquema` matches the target pattern, invariant under letter renaming.
/// Verses without a rhyme letter (`-`, `X`, space) only match target
/// positions that are also unrhymed (`X`).
fn fracao_esquema(esquema: &str, alvo: &str) -> f64 {
    let esc: Vec<char> = esquema.chars().filter(|c| !c.is_whitespace()).collect();
    let alvo: Vec<char> = alvo.chars().collect();
    if esc.len() != alvo.len() || alvo.is_empty() {
        return 0.0;
    }
    let rhymed = |c: char| !matches!(c, '-' | 'X' | 'x');
    let (mut ok, mut total) = (0usize, 0usize);
    for i in 0..alvo.len() {
        for j in (i + 1)..alvo.len() {
            total += 1;
            let alvo_igual = alvo[i] == alvo[j] && rhymed(alvo[i]);
            let esc_igual = esc[i] == esc[j] && rhymed(esc[i]);
            if alvo_igual == esc_igual {
                ok += 1;
            }
        }
    }
    if total == 0 {
        0.0
    } else {
        ok as f64 / total as f64
    }
}

/// Fraction of verses whose metric count is in `aceitas`.
fn fracao_metrica(poema: &Poema, aceitas: &[usize]) -> f64 {
    if poema.versos.is_empty() {
        return 0.0;
    }
    let ok = poema
        .versos
        .iter()
        .filter(|v| aceitas.contains(&v.total_metricas))
        .count();
    ok as f64 / poema.versos.len() as f64
}

/// Derived confidence: weighted mean of verified criteria, as a percent.
/// This replaces the fixed invented 95% the lirica interface used to
/// report for popular forms (issue #28): the number only claims the
/// criteria that were actually checked, each weighted as documented at
/// the call site.
fn confianca_derivada(criterios: &[(f64, f64)]) -> u8 {
    let peso_total: f64 = criterios.iter().map(|(p, _)| p).sum();
    if peso_total == 0.0 {
        return 0;
    }
    let soma: f64 = criterios.iter().map(|(p, f)| p * f.clamp(0.0, 1.0)).sum();
    (100.0 * soma / peso_total).round().clamp(0.0, 100.0) as u8
}

/// Evaluates classical forms plus the Brazilian popular forms absorbed
/// from the lirica interface (issue #28): Galope à Beira-Mar, Pajada
/// Gaúcha (Décima Campeira) and Folheto de Cordel in chained sextilhas.
///
/// Unlike the lirica original, detection verifies every claimed
/// criterion — verse count, per-verse meter, rhyme scheme against the
/// canonical pattern, refrain/lexicon — and `confianca_percentual` is
/// the weighted fraction of criteria actually verified, never a fixed
/// constant. Observations only assert what was checked. A popular form
/// is only reported when its defining marker is present (refrain,
/// campeiro lexicon, or chained sextilha layout) and the derived
/// confidence reaches 50; otherwise the classical evaluator decides.
pub fn avaliar_forma_poetica_expandida(poema: &Poema) -> Option<DiagnosticoForma> {
    let total_versos = poema.versos.len();
    if total_versos == 0 {
        return None;
    }
    let esquema = poema.esquema_rima.clone().unwrap_or_default();

    // 1. Galope à Beira-Mar: décima (10/11 sílabas), refrão "beira do mar",
    //    rimas ABBAACCDDC. Pesos: refrão 40, métrica 30, esquema 30.
    if total_versos == 10 {
        if let Some(ultimo) = poema.linhas_originais.last() {
            let u = ultimo.to_lowercase();
            let refrao =
                u.contains("beira do mar") || u.contains("beira-mar") || u.contains("beiramar");
            if refrao {
                let f_metrica = fracao_metrica(poema, &[10, 11]);
                let f_esquema = fracao_esquema(&esquema, "ABBAACCDDC");
                let confianca =
                    confianca_derivada(&[(40.0, 1.0), (30.0, f_metrica), (30.0, f_esquema)]);
                if confianca >= 50 {
                    return Some(DiagnosticoForma {
                        nome: "Galope à Beira-Mar".to_string(),
                        confianca_percentual: confianca,
                        descricao: "Forma virtuosística da cantoria e do repente nordestino em décimas com ritmo galopante e refrão obrigatório à beira do mar.".to_string(),
                        padrao_esperado: "Décima de 10 versos (10 ou 11 sílabas), rimas ABBAACCDDC com terminação em 'beira do mar'".to_string(),
                        estrutura_detectada: format!("10 versos = {} versos", total_versos),
                        observacoes: vec![
                            "Refrão canônico de encerramento ('beira do mar') identificado no 10º verso.".to_string(),
                            format!(
                                "Métrica de 10/11 sílabas em {:.0}% dos versos; esquema ABBAACCDDC verificado em {:.0}% dos pares.",
                                f_metrica * 100.0,
                                f_esquema * 100.0
                            ),
                        ],
                    });
                }
            }
        }
    }

    // 2. Pajada Gaúcha (Décima Campeira): 10 versos em redondilha maior,
    //    rimas ABBAACCDDC, léxico campeiro. Pesos: léxico 20, métrica 40,
    //    esquema 40. O léxico sozinho não sustenta o diagnóstico.
    if total_versos == 10 {
        let texto = poema.linhas_originais.join(" ").to_lowercase();
        let lexico = [
            "gaucho", "gaúch", "campeir", "pajada", "mission", "guitarra", "pampa",
        ]
        .iter()
        .any(|t| texto.contains(t));
        if lexico {
            let f_metrica = fracao_metrica(poema, &[7]);
            let f_esquema = fracao_esquema(&esquema, "ABBAACCDDC");
            let confianca =
                confianca_derivada(&[(20.0, 1.0), (40.0, f_metrica), (40.0, f_esquema)]);
            if confianca >= 50 {
                return Some(DiagnosticoForma {
                    nome: "Pajada Gaúcha (Décima Campeira)".to_string(),
                    confianca_percentual: confianca,
                    descricao: "Forma poética tradicional e de improviso da cultura gauchesca em Redondilha Maior (7 sílabas), imortalizada por Jayme Caetano Braun.".to_string(),
                    padrao_esperado: "Décima de 10 versos em Redondilha Maior (7 sílabas), rimas espinelianas ABBAACCDDC".to_string(),
                    estrutura_detectada: format!("10 versos = {} versos", total_versos),
                    observacoes: vec![
                        format!(
                            "Léxico campeiro presente; redondilha maior em {:.0}% dos versos; esquema ABBAACCDDC verificado em {:.0}% dos pares.",
                            f_metrica * 100.0,
                            f_esquema * 100.0
                        ),
                    ],
                });
            }
        }
    }

    // 3. Folheto de Cordel: sextilhas encadeadas em redondilha maior,
    //    rimas XAXAXA por estrofe. Pesos: layout 40, métrica 30, rimas 30.
    let num_estrofes = poema.estrofes.len();
    if num_estrofes >= 2 && poema.estrofes.iter().all(|e| e.versos.len() == 6) {
        let f_metrica = fracao_metrica(poema, &[7]);
        // Esquema global é concatenação por estrofe; compara estrofe a estrofe.
        let letras: Vec<char> = esquema.chars().filter(|c| !c.is_whitespace()).collect();
        let f_rimas = if letras.len() == total_versos {
            let soma: f64 = letras
                .chunks(6)
                .map(|c| fracao_esquema(&c.iter().collect::<String>(), "XAXAXA"))
                .sum();
            soma / num_estrofes as f64
        } else {
            0.0
        };
        let confianca = confianca_derivada(&[(40.0, 1.0), (30.0, f_metrica), (30.0, f_rimas)]);
        if confianca >= 50 {
            let mut observacoes = vec![format!(
                "Sequência encadeada de {} sextilhas; redondilha maior em {:.0}% dos versos; rimas pares (XAXAXA) verificadas em {:.0}% dos pares.",
                num_estrofes,
                f_metrica * 100.0,
                f_rimas * 100.0
            )];
            if num_estrofes == 32 {
                observacoes.push(
                    "Folheto de Cordel canônico de 8 páginas (padrão tipográfico clássico de 32 estrofes in-octavo)."
                        .to_string(),
                );
            }
            return Some(DiagnosticoForma {
                nome: if num_estrofes == 32 {
                    "Folheto de Cordel (32 Estrofes Canônicas)".to_string()
                } else {
                    "Folheto de Cordel (Sextilhas Encadeadas)".to_string()
                },
                confianca_percentual: confianca,
                descricao: "Narrativa lírica e épica tradicional da literatura de cordel brasileira, estruturada em sextilhas encadeadas.".to_string(),
                padrao_esperado: "Sextilhas de 6 versos em Redondilha Maior (7 sílabas), rimas ABCBDB ou XAXBXB".to_string(),
                estrutura_detectada: format!(
                    "{} estrofes de 6 versos = {} versos",
                    num_estrofes, total_versos
                ),
                observacoes,
            });
        }
    }

    avaliar_forma_poetica(poema)
}

/// Stable machine-readable code for a poetic-form name, for the JSON
/// contract. Unknown names map to `"outra"`.
pub fn codigo_forma(nome: &str) -> &'static str {
    match nome {
        "Décima Espinela" => "decima_espinela",
        "Soneto Italiano (Petrarquiano)" => "soneto_italiano",
        "Soneto Inglês (Shakespeariano)" => "soneto_ingles",
        "Soneto Inglês (Spenseriano)" => "soneto_spenseriano",
        "Martelo Agalopado" => "martelo_agalopado",
        "Oitava Camoniana (Rima Real)" => "oitava_camoniana",
        "Sextilha de Cordel" => "sextilha_cordel",
        "Quadra / Trova Popular" => "quadra_trova_popular",
        "Haicai" => "haicai",
        "Sonetilha (Sonetino)" => "sonetilha",
        "Septilha de Cordel" => "septilha_cordel",
        "Galope à Beira-Mar" => "galope_beira_mar",
        "Pajada Gaúcha (Décima Campeira)" => "pajada_gaucha",
        "Folheto de Cordel (Sextilhas Encadeadas)" => "folheto_cordel",
        "Folheto de Cordel (32 Estrofes Canônicas)" => "folheto_cordel_32",
        _ => "outra",
    }
}
