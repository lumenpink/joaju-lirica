//! Rhyme detection, phonetic suffix extraction, and poem rhyme scheme analysis.
//!
//! Rhyme terminations are normalized phonetically (issue #29), not
//! orthographically. The normalization is deliberately minimal and
//! deterministic; it covers exactly the equivalences Portuguese spelling
//! hides from a letter comparison:
//!
//! - intervocalic `s` sounds /z/ (`mesa` = `beleza`, both `-eza`);
//! - `ss` and `ç` sound /s/ (`passo` = `braço`, both `-aso`);
//! - final or preconsonantal `z` sounds /s/ (`feliz` = `país`, `-is`;
//!   `vez` = `mês`, `-es`);
//! - the silent `u` of `qu`/`gu` before `e`/`i` is dropped, so it never
//!   enters the termination (`quente` = `mente`, `-ente`);
//! - soft `c`/`g` merge with `s`/`j` (`doce` = `posse`, `foge` = `hoje`);
//! - vowel openness is preserved: open `é`/`ó` stay distinct from the
//!   closed canonical `e`/`o` (from `ê`/`ô` or unaccented spelling), so
//!   `avó` (`-ó`) does **not** rhyme with `avô` (`-o`) and `pé` does not
//!   rhyme with `quê`. Nasal vowels (`ã`, `õ`, closed `â`) stay distinct.
//!
//! Scheme labels never saturate: after `Z` they continue spreadsheet
//! style (`AA`, `AB`, ..., `AZ`, `BA`, ...). A verse with no extractable
//! termination occupies its position in the scheme string with the `-`
//! marker instead of silently shifting every following position.
//! Scheme strings are the concatenation of the per-verse labels; after
//! `Z` labels have two or more characters, so the per-verse label is the
//! authoritative value and the string is a display form.

use crate::phonotactics::*;
use crate::scansion::EscansaoVerso;
use crate::syllabary::separar_silabas_com_spans;
use crate::tonic::descobrir_tonica;
use std::collections::HashMap;

/// Marker occupying the scheme position of a verse whose rhyme
/// termination cannot be extracted.
pub const MARCADOR_SEM_TERMINACAO: &str = "-";

/// Result of rhyme analysis for a verse, within one scheme scope (the
/// whole poem, or a single stanza when computed per stanza).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct InfoRima {
    /// Rhyme scheme label (e.g. "A", "B", ..., "Z", "AA", "AB").
    pub letra: String,
    /// Phonetic rhyme ending suffix (e.g. "-er", "-ente", "-ó").
    pub terminacao: String,
    /// Assonant (toante) scheme label within the same scope: verses
    /// sharing only the vowel sequence from the tonic onward share it.
    pub letra_assonante: String,
}

/// Rhyme schemes of one stanza, with labels restarted at "A".
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct EsquemaEstrofe {
    /// Consonant rhyme scheme of the stanza (e.g. "ABBA", "AB-B").
    pub esquema: String,
    /// Assonant (toante) rhyme scheme of the stanza.
    pub esquema_assonante: String,
    /// Per-verse rhyme info; `None` where no termination is extractable
    /// (the scheme strings carry `-` at that position).
    pub versos: Vec<Option<InfoRima>>,
}

/// Deterministic scheme label for the `indice`-th distinct termination
/// (0-based): `A`..=`Z`, then `AA`, `AB`, ..., `AZ`, `BA`, ... Labels
/// never saturate or repeat.
pub fn rotulo_esquema(indice: usize) -> String {
    let mut n = indice + 1;
    let mut rotulo = Vec::new();
    while n > 0 {
        n -= 1;
        rotulo.push((b'A' + (n % 26) as u8) as char);
        n /= 26;
    }
    rotulo.iter().rev().collect()
}

/// Extracts the phonetically normalized rhyme suffix from the final
/// tonic vowel onward. See the module documentation for the
/// normalization rules.
pub fn extrair_terminacao_rima(verso: &str) -> Option<String> {
    let clean = verso
        .trim()
        .trim_end_matches(|c: char| !c.is_alphabetic() && c != '/' && c != '\'');
    let last_word = clean.split_whitespace().last()?;
    let palavra_limpa: String = last_word.chars().filter(|&c| c.is_alphabetic()).collect();
    if palavra_limpa.is_empty() {
        return None;
    }

    let sils = separar_silabas_com_spans(&palavra_limpa, 0, false);
    if sils.is_empty() {
        return None;
    }

    let idx_tonica = descobrir_tonica(&sils, &palavra_limpa).unwrap_or(sils.len() - 1);

    let mut term = String::new();
    for (i, (s, _)) in sils.iter().enumerate().skip(idx_tonica) {
        if i == idx_tonica {
            let chars: Vec<char> = s.chars().collect();
            let mut v_idx = chars.iter().position(|&c| is_vowel(c)).unwrap_or(0);
            // Silent u of qu/gu before e/i: the termination starts at
            // the pronounced vowel (quente -> -ente, not -uente).
            if chars.get(v_idx).is_some_and(|&c| to_lower(c) == 'u')
                && v_idx > 0
                && matches!(to_lower(chars[v_idx - 1]), 'q' | 'g')
                && chars
                    .get(v_idx + 1)
                    .is_some_and(|&c| matches!(to_lower(c), 'e' | 'é' | 'ê' | 'i' | 'í'))
            {
                v_idx += 1;
            }
            term.push_str(&chars[v_idx..].iter().collect::<String>());
        } else {
            term.push_str(s);
        }
    }

    if term.is_empty() || !term.chars().any(is_vowel) {
        return None;
    }

    Some(normalizar_fonetica(&term))
}

/// Minimal phonetic normalization of a raw rhyme termination.
/// See the module documentation for the rule set.
fn normalizar_fonetica(term: &str) -> String {
    let chars: Vec<char> = term.chars().map(to_lower).collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        let prev = i.checked_sub(1).map(|j| chars[j]);
        let next = chars.get(i + 1).copied();
        let prev_vowel = prev.is_some_and(is_vowel);
        let next_vowel = next.is_some_and(is_vowel);
        let soft_next = next.is_some_and(|n| matches!(n, 'e' | 'é' | 'ê' | 'i' | 'í'));
        match c {
            // Vowels: openness preserved. Open é/ó stay distinct from
            // the closed canonical e/o (ê/ô or unaccented); á/à merge
            // with a (same open /a/), â and the nasals stay distinct.
            'á' | 'à' => out.push('a'),
            'é' => {
                // é before a nasal coda is closed (também = bem).
                let nasal_coda = matches!(next, Some('m' | 'n'))
                    && chars.get(i + 2).is_none_or(|&d| !is_vowel(d));
                out.push(if nasal_coda { 'e' } else { 'é' });
            }
            'ê' => out.push('e'),
            'í' => out.push('i'),
            'ó' => out.push('ó'),
            'ô' => out.push('o'),
            'ú' | 'ü' => out.push('u'),
            'y' => out.push('i'),
            // Silent u of qu/gu before e/i inside the termination
            // (segue -> -eje, like rege).
            'u' if matches!(prev, Some('q' | 'g')) && soft_next => {}
            'ç' => out.push('s'),
            's' => {
                if prev == Some('s') {
                    // ss -> single /s/ (passo -> -aso).
                } else if prev_vowel && next_vowel {
                    out.push('z'); // intervocalic s = /z/ (mesa -> -eza)
                } else {
                    out.push('s');
                }
            }
            'z' => {
                if prev_vowel && next_vowel {
                    out.push('z');
                } else {
                    out.push('s'); // final/preconsonantal z = /s/
                }
            }
            'c' => {
                if next == Some('h') {
                    out.push('x'); // ch = /ʃ/ (fecho -> -exo, like mexo)
                } else if soft_next {
                    // Soft c = /s/ (doce -> -ose); after s it is the
                    // same single /s/ (nasce -> -ase, like passe).
                    if prev != Some('s') {
                        out.push('s');
                    }
                } else {
                    out.push('k');
                }
            }
            'q' => out.push('k'),
            'g' => out.push(if soft_next { 'j' } else { 'g' }),
            'h' => {
                // Silent except in the lh/nh digraphs (ch handled above).
                if matches!(prev, Some('l' | 'n')) {
                    out.push('h');
                }
            }
            _ => out.push(c),
        }
    }
    out
}

/// Assonant (toante) key of a normalized termination: only its vowel
/// sequence, openness preserved (`canto`/`campo` -> `ao`; `avó` -> `ó`
/// still differs from `avô` -> `o`).
pub fn chave_assonante(terminacao_normalizada: &str) -> String {
    terminacao_normalizada
        .chars()
        .filter(|&c| is_vowel(c))
        .collect()
}

/// Extracts the assonant (toante) key of a verse ending.
pub fn extrair_terminacao_assonante(verso: &str) -> Option<String> {
    extrair_terminacao_rima(verso).map(|t| chave_assonante(&t))
}

/// Phonetic relation between two verse endings (or terminal tokens).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelacaoRima {
    /// Same normalized termination: consonant (perfect) rhyme.
    Consoante,
    /// Different terminations, same vowel sequence: assonant rhyme.
    Toante,
    /// Neither consonant nor assonant rhyme.
    SemRima,
    /// At least one ending has no extractable termination.
    Indeterminada,
}

/// Classifies the phonetic relation between two endings. This is the
/// gate rhyme-quality evaluation must pass first: a pair that does not
/// rhyme (`amor`/`casa`) has no pobre/rica quality to evaluate.
pub fn relacao_rima(verso1: &str, verso2: &str) -> RelacaoRima {
    match (
        extrair_terminacao_rima(verso1),
        extrair_terminacao_rima(verso2),
    ) {
        (Some(t1), Some(t2)) => {
            if t1 == t2 {
                RelacaoRima::Consoante
            } else if chave_assonante(&t1) == chave_assonante(&t2) {
                RelacaoRima::Toante
            } else {
                RelacaoRima::SemRima
            }
        }
        _ => RelacaoRima::Indeterminada,
    }
}

fn palavra_normalizada(palavra: &str) -> String {
    palavra
        .chars()
        .filter(|c| c.is_alphabetic())
        .map(|c| match to_lower(c) {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' | 'ü' => 'u',
            'ç' => 'c',
            outro => outro,
        })
        .collect()
}

/// Whether two terminal tokens are the same word (case, punctuation and
/// accents ignored): an identical rhyme, classified explicitly instead
/// of as pobre/rica.
pub fn mesma_palavra(palavra1: &str, palavra2: &str) -> bool {
    let (a, b) = (palavra_normalizada(palavra1), palavra_normalizada(palavra2));
    !a.is_empty() && a == b
}

/// Conservative same-root heuristic for a rhyming pair: one word is the
/// other with a derivational prefix (`desamor`/`amor`, `encanto`/
/// `canto`). The shorter word needs at least four letters so accidental
/// containment (`casa`/`asa`) does not fire. This is a probable-grade
/// verdict, never a confirmed one.
pub fn mesma_raiz_provavel(palavra1: &str, palavra2: &str) -> bool {
    let (a, b) = (palavra_normalizada(palavra1), palavra_normalizada(palavra2));
    if a.is_empty() || a == b {
        return false;
    }
    let (curta, longa) = if a.chars().count() <= b.chars().count() {
        (&a, &b)
    } else {
        (&b, &a)
    };
    curta.chars().count() >= 4
        && longa.chars().count() - curta.chars().count() >= 2
        && longa.ends_with(curta.as_str())
}

fn analisar_escopo(linhas: &[String]) -> (Vec<Option<InfoRima>>, String, String) {
    let mut mapa: HashMap<String, String> = HashMap::new();
    let mut mapa_assonante: HashMap<String, String> = HashMap::new();
    let mut resultado = Vec::new();
    let mut esquema = String::new();
    let mut esquema_assonante = String::new();

    for linha in linhas {
        if let Some(term) = extrair_terminacao_rima(linha) {
            let proxima = mapa.len();
            let letra = mapa
                .entry(term.clone())
                .or_insert_with(|| rotulo_esquema(proxima))
                .clone();
            let chave = chave_assonante(&term);
            let proxima_assonante = mapa_assonante.len();
            let letra_assonante = mapa_assonante
                .entry(chave)
                .or_insert_with(|| rotulo_esquema(proxima_assonante))
                .clone();
            esquema.push_str(&letra);
            esquema_assonante.push_str(&letra_assonante);
            resultado.push(Some(InfoRima {
                letra,
                terminacao: format!("-{}", term),
                letra_assonante,
            }));
        } else {
            // Keep the position: following verses must not shift.
            esquema.push_str(MARCADOR_SEM_TERMINACAO);
            esquema_assonante.push_str(MARCADOR_SEM_TERMINACAO);
            resultado.push(None);
        }
    }

    (resultado, esquema, esquema_assonante)
}

/// Analyzes an array of verse lines as one scope and assigns scheme
/// labels (A, B, C..., Z, AA, AB...) and the overall scheme. Verses
/// without an extractable termination keep their position as `-` in
/// the scheme string and yield `None` in the per-verse list. The
/// scheme is `None` only when no verse has an extractable termination.
pub fn analisar_esquema_rimas(linhas: &[String]) -> (Vec<Option<InfoRima>>, Option<String>) {
    let (resultado, esquema, _assonante) = analisar_escopo(linhas);
    let esquema = if resultado.iter().any(Option::is_some) {
        Some(esquema)
    } else {
        None
    };
    (resultado, esquema)
}

/// Computes the consonant and assonant rhyme schemes per stanza, with
/// labels restarting at "A" in every stanza.
pub fn analisar_esquemas_por_estrofe(estrofes: &[Vec<String>]) -> Vec<EsquemaEstrofe> {
    estrofes
        .iter()
        .map(|linhas| {
            let (versos, esquema, esquema_assonante) = analisar_escopo(linhas);
            EsquemaEstrofe {
                esquema,
                esquema_assonante,
                versos,
            }
        })
        .collect()
}

/// Assigns rhyme labels to scanned verses: the overall-poem label and
/// termination, plus the per-stanza consonant and assonant labels
/// (restarted at "A" in each stanza). Returns the overall scheme and
/// the per-stanza consonant and assonant scheme strings.
pub fn aplicar_esquemas_rima(
    versos: &mut [EscansaoVerso],
    linhas: &[String],
    estrofes_linhas: &[Vec<String>],
) -> (Option<String>, Vec<String>, Vec<String>) {
    let (info_geral, esquema_geral) = analisar_esquema_rimas(linhas);
    for (verso, info) in versos.iter_mut().zip(info_geral) {
        if let Some(info) = info {
            verso.rima = Some(info.letra);
            verso.rima_terminacao = Some(info.terminacao);
        }
    }

    let por_estrofe = analisar_esquemas_por_estrofe(estrofes_linhas);
    let mut offset = 0;
    let mut esquemas = Vec::new();
    let mut esquemas_assonantes = Vec::new();
    for estrofe in por_estrofe {
        for (i, info) in estrofe.versos.iter().enumerate() {
            if let (Some(verso), Some(info)) = (versos.get_mut(offset + i), info) {
                verso.rima_letra_estrofe = Some(info.letra.clone());
                verso.rima_letra_assonante = Some(info.letra_assonante.clone());
            }
        }
        offset += estrofe.versos.len();
        esquemas.push(estrofe.esquema);
        esquemas_assonantes.push(estrofe.esquema_assonante);
    }

    (esquema_geral, esquemas, esquemas_assonantes)
}

/// Qualitative evaluation and acoustic classification of poem rhymes.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct InfoAvaliacaoRima {
    /// Overall rhyme scheme string (e.g. "ABBA", "ABBAACCDDC").
    pub esquema: String,
    /// Spatial arrangement category (e.g. "Interpoladas (Abraçadas)", "Alternadas", "Emparelhadas").
    pub tipo_disposicao: String,
    /// Acoustic purity classification (e.g. "Consoante (Perfeita)", "Toante (Assonante)", "Branca").
    pub pureza_acustica: String,
    /// Percentage of rhymed verses (0 to 100).
    pub percentual_rimado: u8,
}

/// Evaluates rhyme quality, acoustic purity, and disposition pattern across a poem.
pub fn avaliar_qualidade_rimas(poema: &crate::block::Poema) -> InfoAvaliacaoRima {
    let total = poema.versos.len();
    if total == 0 {
        return InfoAvaliacaoRima {
            esquema: String::new(),
            tipo_disposicao: "Sem versos".to_string(),
            pureza_acustica: "Indeterminada".to_string(),
            percentual_rimado: 0,
        };
    }

    let esquema = poema.esquema_rima.clone().unwrap_or_default();

    // Frequency of each overall scheme label (labels may exceed one
    // character after Z, so count per verse, never per character).
    let mut frequencia: HashMap<&str, usize> = HashMap::new();
    for v in &poema.versos {
        if let Some(letra) = &v.rima {
            *frequencia.entry(letra.as_str()).or_insert(0) += 1;
        }
    }
    let versos_rimados = poema
        .versos
        .iter()
        .filter(|v| {
            v.rima
                .as_deref()
                .is_some_and(|l| frequencia.get(l).copied().unwrap_or(0) >= 2)
        })
        .count();

    let percentual_rimado = ((versos_rimados as f32 / total as f32) * 100.0)
        .round()
        .clamp(0.0, 100.0) as u8;

    // Disposition patterns are single-label-per-verse schemes; a `-`
    // marker or a post-Z label cannot match them by construction.
    let tipo_disposicao = match esquema.as_str() {
        "ABBA" => "Interpoladas (Abraçadas)".to_string(),
        "ABAB" => "Alternadas (Cruzadas)".to_string(),
        "AABB" => "Emparelhadas (Geminadas)".to_string(),
        "AAAA" => "Contínuas (Monorrimas)".to_string(),
        "ABCB" => "Alternadas Populares".to_string(),
        "ABBAACCDDC" => "Espinela (Interpoladas e Geminadas)".to_string(),
        "ABABABCC" => "Oitava Real (Alternadas com Dístico)".to_string(),
        s if s.starts_with("ABBAABBA") => "Mista Clássica (Interpoladas nas Quadras)".to_string(),
        s if s.starts_with("ABABABAB") => "Mista Clássica (Alternadas nas Quadras)".to_string(),
        s if s.len() == 6
            && !s.contains(MARCADOR_SEM_TERMINACAO)
            && s.chars().nth(1) == s.chars().nth(3)
            && s.chars().nth(3) == s.chars().nth(5) =>
        {
            "Sextilha de Cordel (Versos Pares)".to_string()
        }
        _ => {
            if percentual_rimado == 0 {
                "Versos Brancos (Sem Rima)".to_string()
            } else if frequencia.values().any(|&count| count >= 2) {
                "Mista / Livre".to_string()
            } else {
                "Sem Esquema Definido".to_string()
            }
        }
    };

    // Acoustic purity: a repeated consonant label is a perfect rhyme by
    // construction of the phonetic normalization. With no consonant
    // rhyme, a repeated assonant label inside a stanza is a toante
    // rhyme; otherwise the verses are blank.
    let tem_consoante = frequencia.values().any(|&count| count >= 2);
    let tem_toante = poema.estrofes.iter().any(|estrofe| {
        let mut freq: HashMap<&str, usize> = HashMap::new();
        for v in &estrofe.versos {
            if let Some(letra) = &v.rima_letra_assonante {
                *freq.entry(letra.as_str()).or_insert(0) += 1;
            }
        }
        freq.values().any(|&count| count >= 2)
    });
    let pureza_acustica = if tem_consoante {
        "Consoante (Perfeita)".to_string()
    } else if tem_toante {
        "Toante (Assonante)".to_string()
    } else {
        "Branca (Versos Soltos)".to_string()
    };

    InfoAvaliacaoRima {
        esquema,
        tipo_disposicao,
        pureza_acustica,
        percentual_rimado,
    }
}
