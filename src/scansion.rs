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
    /// Overall-poem scheme rhyme label if analyzed (e.g. "A", "B", "AA").
    pub rima: Option<String>,
    /// Phonetic rhyme termination (e.g. "-er", "-ente", "-ó").
    pub rima_terminacao: Option<String>,
    /// Scheme label within the verse's stanza, restarted at "A" per
    /// stanza (issue #29).
    pub rima_letra_estrofe: Option<String>,
    /// Assonant (toante) scheme label within the verse's stanza.
    pub rima_letra_assonante: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct SilabaBruta {
    pub(crate) texto: String,
    pub(crate) span: Range<usize>,
    pub(crate) tonica: bool,
    pub(crate) fim_de_palavra: bool,
    /// Atonic clitic/article/conjunction syllable: a whole unstressed
    /// monosyllable (`a`, `o`, `e`, `um`, `se`) or an enclitic pronoun
    /// segment (`toca-a`, `transforma-se`). These are the bridges of
    /// three-vowel elision chains and the only syllables that fuse after
    /// a tonic vowel.
    pub(crate) eh_clitico_atono: bool,
    /// The tonic copula `é`, the one tonic bridge allowed in a
    /// three-vowel chain (`poeta‿é‿um`, `afaga‿é‿a`).
    pub(crate) eh_copula_e: bool,
    /// The syllable's word belongs to a closed function class
    /// (see `phonotactics::is_function_word`).
    pub(crate) palavra_funcao: bool,
    /// The syllable's word is an atonic preposition (`para`, `de`, `em`).
    pub(crate) palavra_preposicao: bool,
    /// Hyphen boundary right after this syllable involving a clitic
    /// segment (`toca-|a`, `contentar-|me|-ei`): vowel contact across it
    /// fuses like a word boundary.
    pub(crate) fronteira_clitica: bool,
    /// Unaccented tonic monosyllable (`si`, `vi`): the one tonic head
    /// that still fuses into an atonic clitic or article.
    pub(crate) eh_monossilabo_sem_acento: bool,
    /// Clitic pronoun head (`se`, `me`, `te`, `lhe`, enclitic segment):
    /// may head a three-vowel chain (`Se‿a‿alguém`).
    pub(crate) cabeca_clitica_pronominal: bool,
    /// The syllable is the conjunction `e`/`ou` as a whole word.
    pub(crate) eh_conjuncao_e: bool,
    /// The syllable's word is `ele`/`ela`/`eles`/`elas`, whose tonic
    /// initial vowel keeps hiatus at the end of a three-vowel chain
    /// (`servia | a ela`).
    pub(crate) palavra_ela: bool,
    pub(crate) bloqueia_sinalefa: bool,
    pub(crate) forcar_sinalefa_proxima: bool,
}

/// Tokenizes a verse line into raw (pre-elision) syllables with the
/// boundary metadata the sinalefa rules and the alternative-scansion
/// generator (issue #30) decide on.
pub(crate) fn coletar_silabas_brutas(
    linha: &str,
    elidir_pontuacao: bool,
    dierese_crescente: bool,
) -> Vec<SilabaBruta> {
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
            let palavra_sem_marcas: String = palavra_limpa
                .chars()
                .filter(|&c| c != '\'' && c != '-' && c != '~')
                .collect();
            let palavra_funcao = is_function_word(&palavra_sem_marcas);
            let eh_copula_e = palavra_sem_marcas.to_lowercase() == "é";

            // Hyphen segments (`toca-a`, `contentar-me-ei`): map each
            // syllable to its segment so clitic boundaries can fuse like
            // word boundaries and enclitic pronouns count as bridges.
            let segmentos: Vec<String> = palavra_limpa
                .split('-')
                .filter(|s| !s.is_empty())
                .map(|s| s.to_lowercase())
                .collect();
            let segmento_da_silaba = segment_index_per_syllable(&sils, &segmentos);
            let segmento_eh_clitico = |seg: usize| {
                seg > 0
                    && segmentos
                        .get(seg)
                        .is_some_and(|s| crate::tonic::CLITIC_SEGMENTS.contains(&s.as_str()))
            };

            for (idx, (texto_sil, span_sil)) in sils.into_iter().enumerate() {
                let eh_fim = idx + 1 == total_sils;
                let texto_limpo: String = texto_sil
                    .chars()
                    .filter(|&c| c != '\'' && c != '-')
                    .collect();
                let seg = segmento_da_silaba.get(idx).copied().unwrap_or(0);
                let ultima_do_segmento = segmento_da_silaba
                    .get(idx + 1)
                    .is_none_or(|&prox_seg| prox_seg != seg);
                let eh_clitico_atono = (total_sils == 1
                    && is_unstressed_monosyllable(&palavra_sem_marcas))
                    || segmento_eh_clitico(seg);
                let fronteira_clitica = ultima_do_segmento
                    && seg + 1 < segmentos.len()
                    && (segmento_eh_clitico(seg) || segmento_eh_clitico(seg + 1));
                silabas_brutas.push(SilabaBruta {
                    texto: texto_limpo,
                    span: span_sil,
                    tonica: idx_tonica == Some(idx),
                    fim_de_palavra: eh_fim,
                    eh_clitico_atono,
                    eh_copula_e,
                    palavra_funcao,
                    palavra_preposicao: is_atonic_preposition(&palavra_sem_marcas),
                    eh_monossilabo_sem_acento: total_sils == 1
                        && !palavra_limpa.chars().any(is_acute_or_circumflex),
                    cabeca_clitica_pronominal: segmento_eh_clitico(seg)
                        || (total_sils == 1
                            && matches!(
                                palavra_sem_marcas.to_lowercase().as_str(),
                                "se" | "me" | "te" | "lhe" | "lhes" | "vos" | "nos"
                            )),
                    eh_conjuncao_e: total_sils == 1
                        && matches!(palavra_sem_marcas.to_lowercase().as_str(), "e" | "ou"),
                    palavra_ela: matches!(
                        palavra_sem_marcas.to_lowercase().as_str(),
                        "ele" | "ela" | "eles" | "elas"
                    ),
                    fronteira_clitica,
                    bloqueia_sinalefa: eh_fim && bloqueia_sinalefa && !forcar_sinalefa,
                    forcar_sinalefa_proxima: eh_fim && forcar_sinalefa,
                });
            }
        }

        i = j;
    }

    silabas_brutas
}

/// Default sinalefa grouping (issue #34 rule; see `pode_fundir_binario`
/// and `pode_fundir_terciario` for the audited decision tree): entry `i`
/// is true when raw syllables `i` and `i + 1` fuse into one poetic
/// syllable in the default reading. Alternative scansions (issue #30)
/// are deviations from exactly this grouping, so the default reading is
/// cost 0 by construction and can never be inverted by a cost table.
pub(crate) fn agrupamento_padrao(silabas_brutas: &[SilabaBruta]) -> Vec<bool> {
    let mut fundidas = vec![false; silabas_brutas.len().saturating_sub(1)];
    let mut idx = 0;
    while idx < silabas_brutas.len() {
        let inicio = &silabas_brutas[idx];
        let mut consumidas = 1usize;

        // Binary fusion, then at most one tertiary link (a chain fuses at
        // most three vowel nuclei), unless a manual `_` override forces
        // the chain further. Manual overrides always win.
        while idx + consumidas < silabas_brutas.len() {
            let prox = &silabas_brutas[idx + consumidas];
            let pode = if consumidas == 1 {
                pode_fundir_binario(inicio, prox)
            } else if consumidas == 2 {
                let ponte = &silabas_brutas[idx + 1];
                ponte.forcar_sinalefa_proxima || pode_fundir_terciario(inicio, ponte, prox)
            } else {
                silabas_brutas[idx + consumidas - 1].forcar_sinalefa_proxima
            };
            if !pode {
                break;
            }
            fundidas[idx + consumidas - 1] = true;
            consumidas += 1;
        }
        idx += consumidas;
    }
    fundidas
}

/// Scans a single line/verse with full custom options.
pub fn escandir_verso_com_opcoes(
    linha: &str,
    elidir_pontuacao: bool,
    dierese_crescente: bool,
    contagem_castilho: bool,
) -> EscansaoVerso {
    // Issue #31: NFD accents and typographic apostrophes normalize
    // before tokenization; syllable spans refer to the normalized line.
    let linha_norm = crate::normalize::normalizar_entrada(linha);
    let silabas_brutas = coletar_silabas_brutas(&linha_norm, elidir_pontuacao, dierese_crescente);
    let fundidas = agrupamento_padrao(&silabas_brutas);

    let mut silabas_poeticas: Vec<SilabaPoetica> = Vec::new();
    // Word-boundary flag per poetic syllable, kept aside for meter
    // classification (the Alexandrine caesura needs it) without widening
    // the public syllable struct.
    let mut fins_de_palavra: Vec<bool> = Vec::new();
    let mut idx = 0;
    while idx < silabas_brutas.len() {
        let mut atual = silabas_brutas[idx].clone();
        let mut consumidas = 1usize;
        while idx + consumidas < silabas_brutas.len() && fundidas[idx + consumidas - 1] {
            let prox = &silabas_brutas[idx + consumidas];
            atual.texto = format!("{}_{}", atual.texto, prox.texto);
            atual.span = atual.span.start..prox.span.end;
            atual.tonica = atual.tonica || prox.tonica;
            atual.fim_de_palavra = prox.fim_de_palavra;
            consumidas += 1;
        }
        idx += consumidas;

        let houve_fusao = atual.texto.contains('_');
        fins_de_palavra.push(atual.fim_de_palavra);
        silabas_poeticas.push(SilabaPoetica {
            texto: atual.texto,
            span: atual.span,
            tonica: atual.tonica,
            numero_metrico: None,
            fusao: houve_fusao,
        });
    }

    finalizar_escansao(silabas_poeticas, fins_de_palavra, contagem_castilho)
}

/// Metric numbering (Castilho rule or full count), tonic scheme and
/// meter classification for an already-grouped poetic syllable list.
/// Shared by the default scansion and by alternative candidates
/// (issue #30), so both number and classify identically.
pub(crate) fn finalizar_escansao(
    mut silabas_poeticas: Vec<SilabaPoetica>,
    fins_de_palavra: Vec<bool>,
    contagem_castilho: bool,
) -> EscansaoVerso {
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
        rima_letra_estrofe: None,
        rima_letra_assonante: None,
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

/// Maps each syllable to its hyphen segment index by consuming syllable
/// text character by character. Falls back to segment 0 for every syllable
/// when the syllable texts do not add up to the segments.
fn segment_index_per_syllable(
    silabas: &[(String, Range<usize>)],
    segmentos: &[String],
) -> Vec<usize> {
    let mut mapa = Vec::with_capacity(silabas.len());
    let mut seg = 0usize;
    let mut consumidos_no_segmento = 0usize;
    for (texto, _) in silabas {
        mapa.push(seg);
        consumidos_no_segmento += texto.chars().filter(|&c| c != '-' && c != '\'').count();
        if segmentos
            .get(seg)
            .is_some_and(|s| consumidos_no_segmento >= s.chars().count())
        {
            seg += 1;
            consumidos_no_segmento = 0;
        }
    }
    if seg > segmentos.len() {
        return vec![0; silabas.len()];
    }
    mapa
}

/// Whether a syllable ends in a vowel that can fuse across a boundary.
/// Falling diphthongs (`-eu`, `-ei`, `-ou`, `-ão`, `-õe`) close with a
/// glide in coda and keep hiatus (`meu amor` scans `meu | a-mor`).
pub(crate) fn termina_em_vogal_fusivel(texto: &str) -> bool {
    let mut chars = texto.chars().rev();
    let Some(ult) = chars.next() else {
        return false;
    };
    if !is_vowel(ult) {
        return false;
    }
    match chars.next() {
        Some(penult) => {
            !((is_vowel(penult) && is_semivowel(ult)) || (is_tilde(penult) && is_vowel(ult)))
        }
        None => true,
    }
}

/// Whether a syllable starts with a vowel sound (`h` + vowel counts).
pub(crate) fn comeca_com_som_vocalico(texto: &str) -> bool {
    let mut chars = texto.chars();
    match (chars.next(), chars.next()) {
        (Some(c), _) if is_vowel(c) => true,
        (Some('h' | 'H'), Some(c)) => is_vowel(c),
        _ => false,
    }
}

/// Binary sinalefa decision between adjacent syllables `a` and `b`
/// (issue #34, audited against the canonical corpus):
///
/// - Manual overrides win: `_` forces fusion, `/` and (when punctuation
///   elision is off) punctuation block it.
/// - After a tonic vowel there is no sinalefa into a full lexical word
///   (`lá | estava`), and the corpus keeps hiatus before clitics and
///   articles too (`É | um contentamento`, `só | a que eles`,
///   `dormirá | em santo leito`): fusion after a tonic vowel only
///   happens from an unaccented tonic monosyllable into an atonic
///   clitic or article, or inside a three-vowel chain where the tonic
///   copula `é` is the bridge (`poeta‿é‿um`).
/// - An unstressed final syllable before a tonic lexical syllable fuses
///   by default (`que‿arde`, `minha‿alma`, `sete‿anos`,
///   `mundo‿anda`): the #34 audit counted 19 canonical fusions of this
///   shape against 5 hiatus readings (`gente | ímpia`,
///   `sempre | ontem`), so hiatus there is a license decided by the
///   target meter (issue #30), not the default. The one systematic
///   exception is a tonic accented high vowel `í`/`ú` after a lexical
///   word (`gente | ímpia`, `ventura | única`), which keeps hiatus
///   like it does inside a word (`sa-í-da`).
/// - Otherwise (atonic before atonic) sinalefa is the default.
fn pode_fundir_binario(a: &SilabaBruta, b: &SilabaBruta) -> bool {
    if a.forcar_sinalefa_proxima {
        return true;
    }
    if !(a.fim_de_palavra || a.fronteira_clitica)
        || a.bloqueia_sinalefa
        || !termina_em_vogal_fusivel(&a.texto)
        || !comeca_com_som_vocalico(&b.texto)
    {
        return false;
    }
    if a.tonica {
        return a.eh_monossilabo_sem_acento && ((b.eh_clitico_atono && !b.tonica) || b.eh_copula_e);
    }
    if b.tonica
        && !a.palavra_funcao
        && !a.eh_clitico_atono
        && b.texto
            .chars()
            .find(|&c| is_vowel(c))
            .is_some_and(|c| matches!(to_lower(c), 'í' | 'ú'))
    {
        return false;
    }
    true
}

/// Tertiary link of a three-vowel elision chain `a‿ponte‿c` (issue #34).
/// The chain fuses up to three vowel nuclei, heterogeneous timbres
/// included, when it starts unstressed and the middle link is an atonic
/// clitic, article or conjunction, or the tonic copula `é`
/// (`poeta‿é‿um`, `afaga‿é‿a`, `venho‿a‿estranhar`,
/// `longe‿o‿ar`), even ending in a tonic lexical syllable
/// (`serra‿a‿águia`, `para‿o‿Amor`).
///
/// Scope guards, from the sentinel matrix and the corpus ratchet: a
/// chain headed by a function word keeps the classical dialefa reading
/// (`como | o acidente`, `que | o espírito`, `que | a alma`,
/// `logo | o arrebatou`) unless the head is a preposition
/// (`para‿o‿Amor`) or a clitic pronoun (`Se‿a‿alguém`,
/// `transforma-se‿o‿amador`). A conjunction bridge does not absorb a
/// tonic lexical syllable (`engenho, e | arte`), and a chain does not
/// absorb the tonic initial vowel of `ele`/`ela` (`servia | a ela`).
/// Remaining dialefa readings (`corre | o infinito`,
/// `esforço; e | a trama`) are meter-decided licenses recorded in the
/// known-deviations allowlist until alternative scansions land (#30).
fn pode_fundir_terciario(a: &SilabaBruta, ponte: &SilabaBruta, c: &SilabaBruta) -> bool {
    if a.tonica {
        return false;
    }
    if !(ponte.fim_de_palavra || ponte.fronteira_clitica)
        || ponte.bloqueia_sinalefa
        || !termina_em_vogal_fusivel(&ponte.texto)
        || !comeca_com_som_vocalico(&c.texto)
    {
        return false;
    }
    let ponte_valida = (ponte.eh_clitico_atono && !ponte.tonica) || ponte.eh_copula_e;
    if !ponte_valida {
        return false;
    }
    if a.palavra_funcao && !a.palavra_preposicao && !a.cabeca_clitica_pronominal {
        return false;
    }
    if ponte.eh_conjuncao_e && c.tonica && !c.palavra_funcao {
        return false;
    }
    if c.palavra_ela && c.tonica {
        return false;
    }
    true
}
