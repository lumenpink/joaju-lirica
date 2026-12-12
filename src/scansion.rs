//! Verse scansion, tokenization, poetic elision (sinalefa), and Castilho metric truncation.

use crate::classifier::classificar_ritmo_com_fronteiras;
use crate::phonotactics::*;
use crate::syllabary::separar_silabas_com_spans;
use crate::tonic::descobrir_tonica;
use std::ops::Range;

/// Representation of a single poetic syllable.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SilabaPoetica {
    /// Visual text of the syllable (e.g. "que_ar" if fused).
    pub texto: String,
    /// Byte span (start..end) in the original input string.
    pub span: Range<usize>,
    /// Whether this syllable receives lexical or metric stress.
    pub tonica: bool,
    /// 1-based metric position (Some(1..=N)) up to the final tonic, or None for post-tonics.
    pub numero_metrico: Option<usize>,
    /// Whether this syllable is a result of cross-word elision (sinalefa).
    pub fusao: bool,
}

/// Complete scansion result for a single verse.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct EscansaoVerso {
    /// Ordered sequence of poetic syllables.
    pub silabas: Vec<SilabaPoetica>,
    /// Total count of metric syllables according to the active rule.
    pub total_metricas: usize,
    /// Positions of all tonic syllables (e.g. [2, 6, 10]).
    pub esquema_tonico: Vec<usize>,
    /// Identified poetic rhythm or meter (e.g. "Decassílabo Heroico").
    pub classificacao: Option<String>,
    /// Scheme rhyme letter if analyzed (e.g. "A", "B").
    pub rima: Option<String>,
    /// Rhyme termination phonemes (e.g. "-er", "-ente").
    pub rima_terminacao: Option<String>,
}

#[derive(Debug, Clone)]
struct SilabaBruta {
    texto: String,
    span: Range<usize>,
    tonica: bool,
    fim_de_palavra: bool,
    eh_monossilabo_sem_acento: bool,
    eh_clitico_atono: bool,
    bloqueia_sinalefa: bool,
    forcar_sinalefa_proxima: bool,
}

/// Scans a single line/verse with full custom options.
pub fn escandir_verso_com_opcoes(
    linha: &str,
    elidir_pontuacao: bool,
    dierese_crescente: bool,
    contagem_castilho: bool,
) -> EscansaoVerso {
    let mut silabas_brutas: Vec<SilabaBruta> = Vec::new();
    let n = linha.len();
    let mut i = 0;

    while i < n {
        // 1. Skip leading whitespace
        while i < n {
            let c = linha[i..].chars().next().unwrap();
            if !c.is_whitespace() {
                break;
            }
            i += c.len_utf8();
        }
        if i >= n {
            break;
        }

        // 2. Standalone '/' between words forces hiatus on the preceding syllable
        let c_char = linha[i..].chars().next().unwrap();
        if c_char == '/' {
            if let Some(last) = silabas_brutas.last_mut() {
                last.bloqueia_sinalefa = true;
                last.forcar_sinalefa_proxima = false;
            }
            i += c_char.len_utf8();
            continue;
        }

        // 3. Collect word characters (alphabetic, '\'', or internal '/')
        let inicio_palavra = i;
        while i < n {
            let c = linha[i..].chars().next().unwrap();
            if c.is_alphabetic() || c == '\'' || c == '-' {
                i += c.len_utf8();
            } else if c == '/'
                && i + 1 < n
                && linha[i + 1..]
                    .chars()
                    .next()
                    .is_some_and(|nc| nc.is_alphabetic())
            {
                // Internal '/' between letters in a word (e.g. sa/úva)
                i += c.len_utf8();
            } else {
                break;
            }
        }
        let fim_palavra = i;
        let fatia_palavra = &linha[inicio_palavra..fim_palavra];

        // 4. Inspect following characters for punctuation, underscores, or slashes
        let mut bloqueia_sinalefa = false;
        let mut forcar_sinalefa = false;
        let mut j = fim_palavra;
        while j < n {
            let c = linha[j..].chars().next().unwrap();
            if c.is_alphabetic() {
                break;
            }
            if c == '/' {
                bloqueia_sinalefa = true;
                forcar_sinalefa = false;
            } else if c == '_' {
                forcar_sinalefa = true;
                bloqueia_sinalefa = false;
            } else if matches!(
                c,
                ',' | ';'
                    | '.'
                    | ':'
                    | '!'
                    | '?'
                    | '—'
                    | '-'
                    | ')'
                    | ']'
                    | '…'
                    | '\"'
                    | '«'
                    | '»'
                    | '”'
            ) && !elidir_pontuacao
            {
                bloqueia_sinalefa = true;
            }
            j += c.len_utf8();
        }

        let palavra_limpa: String = fatia_palavra.chars().filter(|&c| c != '/').collect();
        if !palavra_limpa.is_empty() {
            let sils = separar_silabas_com_spans(fatia_palavra, inicio_palavra, dierese_crescente);
            let idx_tonica = descobrir_tonica(&sils, &palavra_limpa);
            let total_sils = sils.len();
            let eh_monossilabo_sem_acento =
                total_sils == 1 && !palavra_limpa.chars().any(is_acute_or_circumflex);

            for (idx, (texto_sil, span_sil)) in sils.into_iter().enumerate() {
                let eh_fim = idx + 1 == total_sils;
                let texto_limpo: String = texto_sil
                    .chars()
                    .filter(|&c| c != '\'' && c != '-')
                    .collect();
                let eh_clitico_atono = is_unstressed_monosyllable(&texto_limpo);
                silabas_brutas.push(SilabaBruta {
                    texto: texto_limpo,
                    span: span_sil,
                    tonica: idx_tonica == Some(idx),
                    fim_de_palavra: eh_fim,
                    eh_monossilabo_sem_acento,
                    eh_clitico_atono,
                    bloqueia_sinalefa: eh_fim && bloqueia_sinalefa && !forcar_sinalefa,
                    forcar_sinalefa_proxima: eh_fim && forcar_sinalefa,
                });
            }
        }

        i = j;
    }

    // Sinalefa / Elision pass
    let mut silabas_poeticas: Vec<SilabaPoetica> = Vec::new();
    // Word-boundary flag per poetic syllable, kept aside for meter
    // classification (the Alexandrine caesura needs it) without widening
    // the public syllable struct.
    let mut fins_de_palavra: Vec<bool> = Vec::new();
    let mut idx = 0;
    while idx < silabas_brutas.len() {
        let mut atual = silabas_brutas[idx].clone();

        while idx + 1 < silabas_brutas.len() {
            let prox = &silabas_brutas[idx + 1];

            let termina_vogal = atual.texto.chars().last().is_some_and(is_vowel);

            // Ditongos decrescentes finais (orais como -eu, -ei, -ou, -ai, -au ou nasais como -ão, -õe)
            // possuem semivogal de fecho (glide em coda) e não fazem sinalefa canônica, mantendo hiato
            // natural (ex.: "meu amor" -> "meu" | "a-mor", e não "meu_a-mor").
            let termina_em_ditongo = {
                let ultimos: Vec<char> = atual.texto.chars().rev().take(2).collect();
                if ultimos.len() == 2 {
                    let ult = ultimos[0];
                    let penult = ultimos[1];
                    (is_vowel(penult) && is_semivowel(ult)) || (is_tilde(penult) && is_vowel(ult))
                } else {
                    false
                }
            };

            let mut chars_prox = prox.texto.chars();
            let p1 = chars_prox.next();
            let p2 = chars_prox.next();
            let comeca_som_vocalico = p1.is_some_and(is_vowel)
                || (matches!(p1, Some('h' | 'H')) && p2.is_some_and(is_vowel));

            // Vogais tônicas finais (oxítonas e monossílabos acentuados) impõem hiato obrigatório,
            // exceto se for monossílabo sem acento (ex: "si", "ti") ou clítico átono (ex: "se", "me").
            let bloqueia_por_tonica =
                atual.tonica && !atual.eh_monossilabo_sem_acento && !atual.eh_clitico_atono;

            // Sinalefa terciária em cadeia de clíticos: nunca pode absorver uma sílaba tônica seguinte.
            let bloqueia_terciaria_por_tonica = atual.texto.contains('_') && prox.tonica;

            let eh_fusao_terciaria = atual.texto.contains('_');
            let compativel_terciaria = if eh_fusao_terciaria && !atual.eh_clitico_atono {
                // Para palavras plenas com clítico intermediário, a fusão terciária é estrita à crase
                // homófona de vogais de mesmo timbre básico (ex.: "serra a alvorecer" [a + a + a] -> ra_a_al),
                // impedindo falsos tritongos com timbres heterogêneos (ex.: "como o acidente" [o + o + a],
                // "logo o arrebatou" [o + o + a]), que mantêm hiato métrico na tradição clássica.
                let ult_char = atual.texto.chars().last().unwrap_or(' ');
                let prim_char = prox.texto.chars().next().unwrap_or(' ');
                match (timbre_vocalico(ult_char), timbre_vocalico(prim_char)) {
                    (Some(t1), Some(t2)) => t1 == t2,
                    _ => false,
                }
            } else {
                true
            };

            let pode_fundir = (atual.fim_de_palavra
                && !atual.bloqueia_sinalefa
                && termina_vogal
                && !termina_em_ditongo
                && comeca_som_vocalico
                && !bloqueia_por_tonica
                && !bloqueia_terciaria_por_tonica
                && compativel_terciaria)
                || atual.forcar_sinalefa_proxima;

            if pode_fundir {
                atual.texto = format!("{}_{}", atual.texto, prox.texto);
                atual.span = atual.span.start..prox.span.end;
                atual.tonica = atual.tonica || prox.tonica;
                atual.fim_de_palavra = prox.fim_de_palavra;
                atual.bloqueia_sinalefa = prox.bloqueia_sinalefa;
                let forcar_prox = prox.forcar_sinalefa_proxima;
                idx += 1; // Consume next syllable in fusion

                // A sinalefa canônica na métrica lusófona é prioritariamente binária (une 2 sílabas
                // vocálicas contíguas). Não absorve uma 3ª palavra em tritongo, exceto se houver '_'
                // forçado, se for uma cadeia de clíticos monossilábicos contíguos
                // (ex.: "Transforma-se o amador" -> se_o_a; "fez-se a espuma" -> se_a_es)
                // ou se a sílaba intermediária absorvida for um clítico átono (ponte prosódica)
                // entre vogais átonas (ex.: "serra a alvorecer" -> ra_a_al).
                let clitico_ponte_atono = prox.eh_clitico_atono && !prox.tonica && !atual.tonica;
                let cadeia_cliticos_atonos =
                    atual.eh_clitico_atono && prox.eh_clitico_atono && !prox.tonica;
                if !forcar_prox && !cadeia_cliticos_atonos && !clitico_ponte_atono {
                    break;
                }
            } else {
                break;
            }
        }

        let houve_fusao = atual.texto.contains('_');
        fins_de_palavra.push(atual.fim_de_palavra);
        silabas_poeticas.push(SilabaPoetica {
            texto: atual.texto,
            span: atual.span,
            tonica: atual.tonica,
            numero_metrico: None,
            fusao: houve_fusao,
        });

        idx += 1;
    }

    // Metric numbering pass (Castilho rule or full count)
    let mut esquema_tonico = Vec::new();
    let mut total_metricas = 0;

    if contagem_castilho {
        let ultima_tonica_idx = silabas_poeticas.iter().rposition(|s| s.tonica);
        if let Some(ult_idx) = ultima_tonica_idx {
            for (i, s) in silabas_poeticas.iter_mut().enumerate() {
                if i <= ult_idx {
                    total_metricas += 1;
                    s.numero_metrico = Some(total_metricas);
                    if s.tonica {
                        esquema_tonico.push(total_metricas);
                    }
                } else {
                    s.numero_metrico = None;
                }
            }
        } else {
            // No tonic found, count all
            for s in &mut silabas_poeticas {
                total_metricas += 1;
                s.numero_metrico = Some(total_metricas);
            }
        }
    } else {
        for s in &mut silabas_poeticas {
            total_metricas += 1;
            s.numero_metrico = Some(total_metricas);
            if s.tonica {
                esquema_tonico.push(total_metricas);
            }
        }
    }

    let fronteiras_palavra: Vec<usize> = silabas_poeticas
        .iter()
        .zip(fins_de_palavra.iter())
        .filter_map(|(s, fim)| match (s.numero_metrico, fim) {
            (Some(numero), true) => Some(numero),
            _ => None,
        })
        .collect();
    let classificacao =
        classificar_ritmo_com_fronteiras(total_metricas, &esquema_tonico, &fronteiras_palavra);

    EscansaoVerso {
        silabas: silabas_poeticas,
        total_metricas,
        esquema_tonico,
        classificacao,
        rima: None,
        rima_terminacao: None,
    }
}

/// Scans a single line/verse using the standard default options.
///
/// The defaults match the configuration validated by the canonical corpus
/// (`tests/corpus/gabarito_canonico.json`): punctuation does not block
/// sinalefa (`elidir_pontuacao = true`), rising diphthongs are not forced
/// into hiatus, and counting follows the Castilho rule. Use
/// [`escandir_verso_com_opcoes`] to opt out explicitly.
pub fn escandir_verso(linha: &str) -> EscansaoVerso {
    escandir_verso_com_opcoes(linha, true, false, true)
}
