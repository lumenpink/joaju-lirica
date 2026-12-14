//! Alternative scansions with phonological cost and target-meter
//! selection (issue #30).
//!
//! A single greedy scansion cannot resolve genuine ambiguities:
//! `O poeta é um fingidor` needs the three-vowel chain, `Onde a chama
//! da vida ainda arde` needs a dialefa, `violinos` needs syneresis.
//! This module generates candidate readings as *deviations from the
//! default reading* (the audited issue #34 grouping), each deviation
//! carrying a markedness cost, and selects among them when a target
//! meter is known.
//!
//! # Cost model
//!
//! Costs are markedness costs relative to the unmarked default
//! reading, calibrated against the canonical-corpus audit (#34): the
//! default candidate always costs 0 and every operation costs at
//! least 1, so no cost table can silently invert a canonical reading.
//! Without a target meter the chosen reading is therefore exactly the
//! pre-#30 default; alternatives are only exposed, never imposed.
//!
//! | operation code | reading | cost |
//! |---|---|---|
//! | `dialefa_cadeia` | break the second link of a default three-vowel chain (`corre‿o \| infinito`) | 1 |
//! | `dialefa_apos_tonica` | hiatus after a tonic vowel where the default fuses an unaccented tonic monosyllable into a clitic | 1 |
//! | `dialefa_antes_tonica` | hiatus before a tonic syllable where the default fuses (`sempre \| ontem`) | 2 |
//! | `sinalefa_cadeia` | fuse the third link of a chain the default keeps in dialefa (`que‿a‿alma`) | 2 |
//! | `sinerese_crescente` | syneresis of semivowel + strong vowel (`vi-o` → `vio`) | 2 (+1 if either nucleus is tonic) |
//! | `dierese_crescente` | dieresis of a rising diphthong (`rio` → `ri-o`) | 2 (+1 if the syllable is tonic) |
//! | `dialefa_atona` | hiatus between two atonic syllables where the default fuses (`que \| a`) | 3 |
//! | `sinalefa_apos_tonica_clitico` | fusion after a tonic vowel into an atonic clitic/article (`É‿um`) | 3 |
//! | `sinalefa_antes_tonica_lexical` | fusion before a tonic accented `í`/`ú` (`gente‿ímpia`) | 3 |
//! | `sinerese_fortes` | syneresis of two strong vowels (`po-e-ta` → `poe-ta`) | 3 (+1 if either nucleus is tonic) |
//! | `sinerese_decrescente` | syneresis forming a falling diphthong (`a-in-da` → `ain-da`, `di-ur-nas`) | 3 (+1 if either nucleus is tonic) |
//! | `sinalefa_apos_tonica` | fusion after a tonic vowel into a lexical word (`lá‿estava`) | 4 (5 before a tonic syllable) |
//! | `sinalefa_apos_ditongo` | fusion after a falling/nasal diphthong (`não‿era`) | 5 |
//! | `sinerese_hiato_acentuado` | syneresis into a tonic accented `í`/`ú` (`sa-í-da`) | 5 |
//!
//! Manual markers are never toggled: `/` (forced hiatus), `_` (forced
//! sinalefa) and, when punctuation elision is off, punctuation-blocked
//! boundaries keep the author's/configured reading in every candidate.
//! A fused group never exceeds three vowel nuclei (the #34 chain
//! limit), unless the default itself was manually forced further.
//!
//! # Bounds and ordering
//!
//! Candidates combine at most [`MAX_OPERACOES_POR_CANDIDATA`]
//! operations, which covers every license in the canonical corpus
//! (the most expensive, `Era o poeta de Teos que a suspendia`, needs
//! two synereses). Ordering is deterministic: cost ascending, then
//! fewer operations, then operation position/code lexicographically,
//! then metric count, then syllable text. Interfaces expose at most
//! [`MAX_ALTERNATIVAS_EXPOSTAS`] candidates by cost, plus the chosen
//! or stanza-suggested candidate when it falls outside that window,
//! so a long verse cannot explode the output.
//!
//! Generation itself is bounded too (issue #45): enumerating every
//! subset of decisions of a vowel-dense verse was a denial of
//! service (`a` x100 produced tens of thousands of candidates and
//! seconds of CPU, freezing the lirica WASM tab). Single operations
//! are always enumerated in full; pairs and triples are enumerated
//! in full while the decision count stays under
//! [`LIMITE_DECISOES_ENUMERACAO_TOTAL`], and beyond it only within a
//! local window of [`JANELA_DECISOES_LOCAIS`] raw syllables —
//! licenses combine operations that are close together, and the
//! corpus never reaches the threshold. Deduplication is incremental
//! and the distinct-candidate count is hard-capped at
//! [`MAX_CANDIDATAS_DISTINTAS`]. When any bound actually restricts
//! generation, [`gerar_candidatas_com_limite`] reports it so the
//! contract can warn (`alternativas_limitadas`) instead of silently
//! presenting a partial list as complete.

use crate::classifier::codigo_metro;
use crate::phonotactics::*;
use crate::scansion::{
    agrupamento_padrao, coletar_silabas_brutas, comeca_com_som_vocalico, finalizar_escansao,
    termina_em_vogal_fusivel, EscansaoVerso, SilabaBruta, SilabaPoetica,
};

/// Maximum alternatives exposed by cost in the JSON contract; the
/// chosen/suggested candidate is always included even past this cap.
pub const MAX_ALTERNATIVAS_EXPOSTAS: usize = 8;

/// Maximum deviation operations combined into one candidate.
pub const MAX_OPERACOES_POR_CANDIDATA: usize = 3;

/// A verse is ambiguous when another reading with a different metric
/// count exists within this cost (one common license), or when the
/// stanza-dominant meter suggests a different reading.
pub const LIMIAR_CUSTO_AMBIGUIDADE: u32 = 4;

/// Above this many licensable decisions in a verse, pair and triple
/// combinations are only enumerated inside the local decision window
/// (issue #45). Canonical-corpus verses stay far below this.
pub const LIMITE_DECISOES_ENUMERACAO_TOTAL: usize = 48;

/// Raw-syllable span inside which multi-operation combinations are
/// still enumerated when generation is bounded (issue #45).
pub const JANELA_DECISOES_LOCAIS: usize = 16;

/// Hard cap on distinct candidates kept during generation; a
/// defensive bound so memory stays proportional to the output the
/// contract can expose, not to the subset space (issue #45).
pub const MAX_CANDIDATAS_DISTINTAS: usize = 2048;

/// Result of candidate generation: the ordered candidates plus
/// whether a generation bound (issue #45) actually restricted the
/// enumeration, in which case the list may be partial for verses
/// with an extreme number of licensable decisions.
#[derive(Debug, Clone)]
pub struct CandidatasGeradas {
    /// Ordered, deduplicated candidates; the first is the default.
    pub candidatas: Vec<CandidataEscansao>,
    /// True when generation was bounded and may be partial.
    pub limitada: bool,
}

/// One deviation operation applied to reach a candidate reading.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OperacaoEscansao {
    /// Stable operation code (see the cost table in the module docs).
    pub codigo: String,
    /// Portuguese explanation naming the syllables involved.
    pub descricao: String,
    /// 1-based index of the raw syllable where the operation starts.
    pub posicao: usize,
    /// Markedness cost of this operation.
    pub custo: u32,
}

/// One candidate scansion of a verse, with its total cost and the
/// operations that distinguish it from the default reading (empty for
/// the default itself, which always costs 0).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CandidataEscansao {
    /// The full scansion of this candidate.
    pub escansao: EscansaoVerso,
    /// Total markedness cost (sum of operation costs).
    pub custo: u32,
    /// Deviation operations from the default reading.
    pub operacoes: Vec<OperacaoEscansao>,
}

impl CandidataEscansao {
    /// Whether this is the default (pre-#30) reading.
    pub fn eh_padrao(&self) -> bool {
        self.operacoes.is_empty()
    }
}

/// A parsed target meter (`metro_alvo`): a stable meter code (or a
/// bare syllable count) plus the metric total it requires.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetroAlvo {
    /// Normalized meter code, e.g. `decassilabo_heroico`, or the bare
    /// count as written, e.g. `10`.
    pub codigo: String,
    /// Required metric syllable count.
    pub total: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TipoDecisao {
    /// Flip the fusion state of the boundary after raw syllable `i`.
    Fronteira,
    /// Merge raw syllables `i` and `i + 1` inside a word (syneresis).
    Sinerese,
    /// Split raw syllable `i` at this byte offset in its text
    /// (dieresis of a rising diphthong).
    Dierese(usize),
}

#[derive(Debug, Clone)]
struct Decisao {
    tipo: TipoDecisao,
    indice: usize,
    operacao: OperacaoEscansao,
}

fn operacao(codigo: &str, descricao: String, posicao: usize, custo: u32) -> OperacaoEscansao {
    OperacaoEscansao {
        codigo: codigo.to_string(),
        descricao,
        posicao,
        custo,
    }
}

/// First vowel of a syllable text, skipping a silent initial `h`.
fn primeira_vogal(texto: &str) -> Option<char> {
    texto.chars().find(|&c| is_vowel(c))
}

/// Last vowel of a syllable text.
fn ultima_vogal(texto: &str) -> Option<char> {
    texto.chars().rev().find(|&c| is_vowel(c))
}

/// Boundary-toggle decision (dialefa or extra sinalefa) for the
/// boundary after raw syllable `i`, when one is licensable.
fn decisao_fronteira(
    brutas: &[SilabaBruta],
    padrao: &[bool],
    grupo_inicio: &[usize],
    grupo_tamanho: &[usize],
    i: usize,
) -> Option<Decisao> {
    let a = &brutas[i];
    let b = &brutas[i + 1];
    // Manual markers and configured punctuation blocks always win.
    if a.forcar_sinalefa_proxima || a.bloqueia_sinalefa {
        return None;
    }
    if !(a.fim_de_palavra || a.fronteira_clitica) || !comeca_com_som_vocalico(&b.texto) {
        return None;
    }
    let posicao = i + 1;
    if padrao[i] {
        // Dialefa: break a default sinalefa.
        let segundo_elo = grupo_tamanho[i] >= 3 && i > grupo_inicio[i];
        let (codigo, custo) = if segundo_elo {
            ("dialefa_cadeia", 1)
        } else if a.tonica {
            ("dialefa_apos_tonica", 1)
        } else if b.tonica {
            ("dialefa_antes_tonica", 2)
        } else {
            ("dialefa_atona", 3)
        };
        Some(Decisao {
            tipo: TipoDecisao::Fronteira,
            indice: i,
            operacao: operacao(
                codigo,
                format!(
                    "Dialefa entre '{}' e '{}': hiato onde a leitura padrão faz sinalefa",
                    a.texto, b.texto
                ),
                posicao,
                custo,
            ),
        })
    } else if termina_em_vogal_fusivel(&a.texto) {
        // Extra sinalefa where the default keeps hiatus.
        let terceiro_elo =
            i > 0 && padrao[i - 1] && ((a.eh_clitico_atono && !a.tonica) || a.eh_copula_e);
        let (codigo, custo) = if a.tonica {
            if b.eh_clitico_atono && !b.tonica {
                ("sinalefa_apos_tonica_clitico", 3)
            } else if b.tonica {
                ("sinalefa_apos_tonica", 5)
            } else {
                ("sinalefa_apos_tonica", 4)
            }
        } else if terceiro_elo {
            ("sinalefa_cadeia", 2)
        } else {
            // The only remaining binary block is a tonic accented
            // í/ú starting the next word (gente | ímpia).
            ("sinalefa_antes_tonica_lexical", 3)
        };
        Some(Decisao {
            tipo: TipoDecisao::Fronteira,
            indice: i,
            operacao: operacao(
                codigo,
                format!(
                    "Sinalefa entre '{}' e '{}': fusão onde a leitura padrão mantém hiato",
                    a.texto, b.texto
                ),
                posicao,
                custo,
            ),
        })
    } else if a.texto.chars().last().is_some_and(is_vowel) {
        // Falling/nasal diphthong coda (não‿era, Sou‿a): licensable
        // only at high markedness.
        Some(Decisao {
            tipo: TipoDecisao::Fronteira,
            indice: i,
            operacao: operacao(
                "sinalefa_apos_ditongo",
                format!("Sinalefa após ditongo entre '{}' e '{}'", a.texto, b.texto),
                posicao,
                5,
            ),
        })
    } else {
        None
    }
}

/// Syneresis decision merging raw syllables `i` and `i + 1` inside a
/// word, when they meet in vowel hiatus.
fn decisao_sinerese(brutas: &[SilabaBruta], i: usize) -> Option<Decisao> {
    let a = &brutas[i];
    let b = &brutas[i + 1];
    if a.fim_de_palavra || a.fronteira_clitica {
        return None;
    }
    if !a.texto.chars().last().is_some_and(is_vowel) || !comeca_com_som_vocalico(&b.texto) {
        return None;
    }
    let va = ultima_vogal(&a.texto)?;
    let vb = primeira_vogal(&b.texto)?;
    let (codigo, base) = if matches!(to_lower(vb), 'í' | 'ú') {
        ("sinerese_hiato_acentuado", 5)
    } else if is_semivowel(va) && is_strong_vowel(vb) {
        ("sinerese_crescente", 2)
    } else if is_strong_vowel(va) && is_strong_vowel(vb) {
        ("sinerese_fortes", 3)
    } else {
        // Strong + semivowel (a-in-da) or semivowel + semivowel
        // (di-ur-nas): syneresis forming a falling diphthong.
        ("sinerese_decrescente", 3)
    };
    let custo = if codigo != "sinerese_hiato_acentuado" && (a.tonica || b.tonica) {
        base + 1
    } else {
        base
    };
    Some(Decisao {
        tipo: TipoDecisao::Sinerese,
        indice: i,
        operacao: operacao(
            codigo,
            format!("Sinérese de '{}' e '{}' num só núcleo", a.texto, b.texto),
            i + 1,
            custo,
        ),
    })
}

/// Dieresis decision splitting a rising diphthong inside raw syllable
/// `i` (`rio` → `ri-o`, post-tonic `reo` → `re-o`). The mute `u` of
/// `qu`/`gu` and the lexical contraction `ao`/`aos` never split.
fn decisao_dierese(linha: &str, brutas: &[SilabaBruta], i: usize) -> Option<Decisao> {
    let silaba = &brutas[i];
    let texto = &silaba.texto;
    let lower = texto.to_lowercase();
    if lower == "ao" || lower == "aos" {
        return None;
    }
    // The split span arithmetic assumes the display text is the
    // original slice (no manual markers inside the syllable).
    if linha.get(silaba.span.clone()) != Some(texto.as_str()) {
        return None;
    }
    let chars: Vec<(usize, char)> = texto.char_indices().collect();
    for par in chars.windows(2) {
        let (byte_c, c) = par[0];
        let (byte_p, p) = par[1];
        let _ = byte_c;
        let crescente = is_semivowel(c) && is_strong_vowel(p);
        let fortes_atonas = matches!(to_lower(c), 'e' | 'o')
            && matches!(to_lower(p), 'a' | 'e' | 'o')
            && !is_accented_vowel(c)
            && !is_accented_vowel(p);
        if !crescente && !fortes_atonas {
            continue;
        }
        // Mute u in qu/gu (que, guarda) is not a diphthong glide.
        if to_lower(c) == 'u' {
            let anterior = texto[..par[0].0].chars().last().map(to_lower);
            if matches!(anterior, Some('q' | 'g')) {
                continue;
            }
        }
        let custo = if silaba.tonica { 3 } else { 2 };
        return Some(Decisao {
            tipo: TipoDecisao::Dierese(byte_p),
            indice: i,
            operacao: operacao(
                "dierese_crescente",
                format!(
                    "Diérese do ditongo crescente em '{}': '{}' e '{}' em núcleos separados",
                    texto,
                    &texto[..byte_p],
                    &texto[byte_p..]
                ),
                i + 1,
                custo,
            ),
        });
    }
    None
}

/// Whether a subset of decisions is internally consistent: dieresis
/// of a syllable cannot combine with syneresis merging that syllable
/// into a neighbour (the two would fight over the same nucleus).
fn subconjunto_consistente(decisoes: &[Decisao], escolhidas: &[usize]) -> bool {
    for &x in escolhidas {
        for &y in escolhidas {
            let (dx, dy) = (&decisoes[x], &decisoes[y]);
            if matches!(dx.tipo, TipoDecisao::Dierese(_))
                && dy.tipo == TipoDecisao::Sinerese
                && (dy.indice == dx.indice || dy.indice + 1 == dx.indice)
            {
                return false;
            }
        }
    }
    true
}

struct Unidade {
    texto: String,
    span: std::ops::Range<usize>,
    tonica: bool,
    fim_de_palavra: bool,
    raw_inicio: usize,
    raw_fim: usize,
}

/// Builds the candidate for one subset of decisions, or `None` when
/// the subset would fuse more than three vowel nuclei into one
/// poetic syllable (beyond a manually forced default group).
#[allow(clippy::too_many_arguments)]
fn montar_candidata(
    brutas: &[SilabaBruta],
    padrao: &[bool],
    grupos_padrao: &[(usize, usize)],
    decisoes: &[Decisao],
    escolhidas: &[usize],
    contagem_castilho: bool,
) -> Option<CandidataEscansao> {
    let tem = |tipo: TipoDecisao, indice: usize| {
        escolhidas
            .iter()
            .any(|&d| decisoes[d].tipo == tipo && decisoes[d].indice == indice)
    };
    let dierese_em = |indice: usize| {
        escolhidas.iter().find_map(|&d| match decisoes[d].tipo {
            TipoDecisao::Dierese(byte) if decisoes[d].indice == indice => Some(byte),
            _ => None,
        })
    };

    // Units: raw syllables after dieresis splits and syneresis merges.
    let mut unidades: Vec<Unidade> = Vec::new();
    let mut i = 0;
    while i < brutas.len() {
        if let Some(byte) = dierese_em(i) {
            let s = &brutas[i];
            unidades.push(Unidade {
                texto: s.texto[..byte].to_string(),
                span: s.span.start..s.span.start + byte,
                tonica: false,
                fim_de_palavra: false,
                raw_inicio: i,
                raw_fim: i,
            });
            unidades.push(Unidade {
                texto: s.texto[byte..].to_string(),
                span: s.span.start + byte..s.span.end,
                // Stress, when present, sits on the strong vowel.
                tonica: s.tonica,
                fim_de_palavra: s.fim_de_palavra,
                raw_inicio: i,
                raw_fim: i,
            });
            i += 1;
        } else if tem(TipoDecisao::Sinerese, i) {
            let inicio = i;
            let mut texto = brutas[i].texto.clone();
            let mut tonica = brutas[i].tonica;
            while tem(TipoDecisao::Sinerese, i) && i + 1 < brutas.len() {
                i += 1;
                texto.push_str(&brutas[i].texto);
                tonica = tonica || brutas[i].tonica;
            }
            unidades.push(Unidade {
                texto,
                span: brutas[inicio].span.start..brutas[i].span.end,
                tonica,
                fim_de_palavra: brutas[i].fim_de_palavra,
                raw_inicio: inicio,
                raw_fim: i,
            });
            i += 1;
        } else {
            let s = &brutas[i];
            unidades.push(Unidade {
                texto: s.texto.clone(),
                span: s.span.clone(),
                tonica: s.tonica,
                fim_de_palavra: s.fim_de_palavra,
                raw_inicio: i,
                raw_fim: i,
            });
            i += 1;
        }
    }

    // Fuse units across word boundaries: default state flipped by a
    // boundary decision. Dieresis parts share a raw index and never
    // fuse back together.
    let mut silabas: Vec<SilabaPoetica> = Vec::new();
    let mut fins: Vec<bool> = Vec::new();
    let mut u = 0;
    while u < unidades.len() {
        let mut v = u;
        while v + 1 < unidades.len() {
            let fronteira = unidades[v].raw_fim;
            if unidades[v + 1].raw_inicio != fronteira + 1 {
                break;
            }
            let fundida = padrao[fronteira] ^ tem(TipoDecisao::Fronteira, fronteira);
            if !fundida {
                break;
            }
            v += 1;
        }
        let grupo = &unidades[u..=v];
        if grupo.len() > 3 {
            // Only a manually forced default group may exceed three
            // nuclei, and only while it stays exactly as forced.
            let intervalo = (grupo[0].raw_inicio, grupo[grupo.len() - 1].raw_fim);
            let intacto = grupos_padrao.contains(&intervalo)
                && !(intervalo.0..intervalo.1).any(|f| tem(TipoDecisao::Fronteira, f));
            if !intacto {
                return None;
            }
        }
        silabas.push(SilabaPoetica {
            texto: grupo
                .iter()
                .map(|un| un.texto.as_str())
                .collect::<Vec<_>>()
                .join("_"),
            span: grupo[0].span.start..grupo[grupo.len() - 1].span.end,
            tonica: grupo.iter().any(|un| un.tonica),
            numero_metrico: None,
            fusao: grupo.len() > 1,
        });
        fins.push(grupo[grupo.len() - 1].fim_de_palavra);
        u = v + 1;
    }

    let operacoes: Vec<OperacaoEscansao> = escolhidas
        .iter()
        .map(|&d| decisoes[d].operacao.clone())
        .collect();
    let custo = operacoes.iter().map(|op| op.custo).sum();
    Some(CandidataEscansao {
        escansao: finalizar_escansao(silabas, fins, contagem_castilho),
        custo,
        operacoes,
    })
}

/// Generates the candidate scansions of a verse within
/// [`MAX_OPERACOES_POR_CANDIDATA`] deviation operations, deduplicated
/// and ordered by the deterministic tie-breaking documented in the
/// module header. The first candidate is always the default reading
/// at cost 0. Equivalent to [`gerar_candidatas_com_limite`] without
/// the bounded-generation flag.
pub fn gerar_candidatas(
    linha: &str,
    elidir_pontuacao: bool,
    dierese_crescente: bool,
    contagem_castilho: bool,
) -> Vec<CandidataEscansao> {
    gerar_candidatas_com_limite(
        linha,
        elidir_pontuacao,
        dierese_crescente,
        contagem_castilho,
    )
    .candidatas
}

/// Like [`gerar_candidatas`], but also reports whether a generation
/// bound (issue #45) restricted the enumeration: above
/// [`LIMITE_DECISOES_ENUMERACAO_TOTAL`] decisions, multi-operation
/// combinations are only enumerated inside a local window, and the
/// distinct-candidate cap can stop generation early. Normal verses
/// are never bounded, so their candidate lists are exactly the
/// pre-#45 ones.
pub fn gerar_candidatas_com_limite(
    linha: &str,
    elidir_pontuacao: bool,
    dierese_crescente: bool,
    contagem_castilho: bool,
) -> CandidatasGeradas {
    // Issue #31: same normalization as the default scansion, so
    // candidate spans refer to the normalized line.
    let linha_norm = crate::normalize::normalizar_entrada(linha);
    let linha = linha_norm.as_str();
    let brutas = coletar_silabas_brutas(linha, elidir_pontuacao, dierese_crescente);
    if brutas.is_empty() {
        return CandidatasGeradas {
            candidatas: Vec::new(),
            limitada: false,
        };
    }
    let padrao = agrupamento_padrao(&brutas);

    // Default group (start, size) per raw syllable, for dialefa cost
    // classification and the three-nuclei chain guard.
    let mut grupo_inicio = vec![0usize; brutas.len()];
    let mut grupo_tamanho = vec![1usize; brutas.len()];
    let mut grupos_padrao: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < brutas.len() {
        let inicio = i;
        while i + 1 < brutas.len() && padrao[i] {
            i += 1;
        }
        grupos_padrao.push((inicio, i));
        for k in inicio..=i {
            grupo_inicio[k] = inicio;
            grupo_tamanho[k] = i - inicio + 1;
        }
        i += 1;
    }

    let mut decisoes: Vec<Decisao> = Vec::new();
    for i in 0..brutas.len().saturating_sub(1) {
        if let Some(d) = decisao_fronteira(&brutas, &padrao, &grupo_inicio, &grupo_tamanho, i) {
            decisoes.push(d);
        }
        if let Some(d) = decisao_sinerese(&brutas, i) {
            decisoes.push(d);
        }
    }
    for i in 0..brutas.len() {
        if let Some(d) = decisao_dierese(linha, &brutas, i) {
            decisoes.push(d);
        }
    }
    // Stable decision order for deterministic enumeration.
    decisoes.sort_by(|x, y| {
        (x.indice, x.operacao.codigo.as_str()).cmp(&(y.indice, y.operacao.codigo.as_str()))
    });

    // Deduplication key and deterministic candidate ordering,
    // unchanged from the pre-#45 generation.
    let chave = |c: &CandidataEscansao| {
        let textos: Vec<&str> = c
            .escansao
            .silabas
            .iter()
            .map(|s| s.texto.as_str())
            .collect();
        format!(
            "{}|{:?}|{}",
            textos.join("-"),
            c.escansao.esquema_tonico,
            c.escansao.total_metricas
        )
    };
    let ordem = |c: &CandidataEscansao| {
        (
            c.custo,
            c.operacoes.len(),
            c.operacoes
                .iter()
                .map(|op| (op.posicao, op.codigo.clone()))
                .collect::<Vec<_>>(),
            c.escansao.total_metricas,
            c.escansao
                .silabas
                .iter()
                .map(|s| s.texto.clone())
                .collect::<Vec<_>>(),
        )
    };

    // Enumerate subsets of up to MAX_OPERACOES_POR_CANDIDATA
    // decisions, deduplicating incrementally (issue #45): memory
    // tracks distinct readings, never the raw subset space. Above
    // the full-enumeration threshold, pairs and triples are only
    // combined inside the local decision window; single operations
    // are always enumerated in full.
    let limitada_janela = decisoes.len() > LIMITE_DECISOES_ENUMERACAO_TOTAL;
    let mut limitada = false;
    let mut por_chave: std::collections::BTreeMap<String, CandidataEscansao> =
        std::collections::BTreeMap::new();
    let n = decisoes.len();
    let max_k = MAX_OPERACOES_POR_CANDIDATA.min(n);
    'enumeracao: for k in 0..=max_k {
        let mut combinacao: Vec<usize> = (0..k).collect();
        loop {
            if k >= 2 && limitada_janela {
                let primeira = decisoes[combinacao[0]].indice;
                let ultima = decisoes[combinacao[k - 1]].indice;
                if ultima - primeira > JANELA_DECISOES_LOCAIS {
                    limitada = true;
                } else if subconjunto_consistente(&decisoes, &combinacao) {
                    if let Some(c) = montar_candidata(
                        &brutas,
                        &padrao,
                        &grupos_padrao,
                        &decisoes,
                        &combinacao,
                        contagem_castilho,
                    ) {
                        let chave_c = chave(&c);
                        match por_chave.get(&chave_c) {
                            Some(existente) if ordem(existente) <= ordem(&c) => {}
                            _ => {
                                por_chave.insert(chave_c, c);
                            }
                        }
                        if por_chave.len() >= MAX_CANDIDATAS_DISTINTAS {
                            limitada = true;
                            break 'enumeracao;
                        }
                    }
                }
            } else if subconjunto_consistente(&decisoes, &combinacao) {
                if let Some(c) = montar_candidata(
                    &brutas,
                    &padrao,
                    &grupos_padrao,
                    &decisoes,
                    &combinacao,
                    contagem_castilho,
                ) {
                    let chave_c = chave(&c);
                    match por_chave.get(&chave_c) {
                        Some(existente) if ordem(existente) <= ordem(&c) => {}
                        _ => {
                            por_chave.insert(chave_c, c);
                        }
                    }
                    if por_chave.len() >= MAX_CANDIDATAS_DISTINTAS {
                        limitada = true;
                        break 'enumeracao;
                    }
                }
            }
            // Next combination in lexicographic index order.
            let mut avancou = false;
            for pos in (0..k).rev() {
                if combinacao[pos] < n - k + pos {
                    combinacao[pos] += 1;
                    for prox in pos + 1..k {
                        combinacao[prox] = combinacao[prox - 1] + 1;
                    }
                    avancou = true;
                    break;
                }
            }
            if !avancou {
                break;
            }
        }
    }

    let mut candidatas: Vec<CandidataEscansao> = por_chave.into_values().collect();
    candidatas.sort_by_key(|x| ordem(x));
    CandidatasGeradas {
        candidatas,
        limitada,
    }
}

/// Parses a `metro_alvo` value: a meter code (`decassilabo_heroico`,
/// `redondilha_maior`, `alexandrino_classico`, …), a bare syllable
/// count (`10`), or accented/spaced spellings (`Decassílabo Heroico`).
/// Returns `None` for values the engine does not know, so callers can
/// warn instead of silently ignoring the target.
pub fn interpretar_metro_alvo(valor: &str) -> Option<MetroAlvo> {
    // Issue #46: a signed value is not a syllable count. Without this
    // guard the `-` below folds into a separator and "-5" parses as
    // the bare count 5, silently accepting a target never asked for.
    let bruto = valor.trim();
    if bruto.starts_with('-') || bruto.starts_with('+') || bruto.starts_with('\u{2212}') {
        return None;
    }
    let mut normalizado = String::new();
    for c in valor.trim().to_lowercase().chars() {
        let c = match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' | 'ü' => 'u',
            'ç' => 'c',
            ' ' | '-' => '_',
            outro => outro,
        };
        if c == '_' && (normalizado.is_empty() || normalizado.ends_with('_')) {
            continue;
        }
        normalizado.push(c);
    }
    let normalizado = normalizado.trim_end_matches('_').to_string();
    if let Ok(total) = normalizado.parse::<usize>() {
        if (1..=20).contains(&total) {
            return Some(MetroAlvo {
                codigo: normalizado,
                total,
            });
        }
        return None;
    }
    let (codigo, total) = match normalizado.as_str() {
        "monossilabo" => ("monossilabo", 1),
        "dissilabo" => ("dissilabo", 2),
        "trissilabo" => ("trissilabo", 3),
        "tetrassilabo" => ("tetrassilabo", 4),
        "pentassilabo" => ("pentassilabo", 5),
        "redondilha_menor" => ("redondilha_menor", 5),
        "hexassilabo" => ("hexassilabo", 6),
        "heptassilabo" => ("heptassilabo", 7),
        "redondilha_maior" => ("redondilha_maior", 7),
        "octossilabo" => ("octossilabo", 8),
        "eneassilabo" => ("eneassilabo", 9),
        "decassilabo" => ("decassilabo", 10),
        "decassilabo_heroico" | "heroico" => ("decassilabo_heroico", 10),
        "decassilabo_safico" | "safico" => ("decassilabo_safico", 10),
        "decassilabo_martelo" | "martelo" => ("decassilabo_martelo", 10),
        "hendecassilabo" => ("hendecassilabo", 11),
        "dodecassilabo" => ("dodecassilabo", 12),
        "alexandrino" | "alexandrino_classico" => ("alexandrino_classico", 12),
        _ => return None,
    };
    Some(MetroAlvo {
        codigo: codigo.to_string(),
        total,
    })
}

/// Whether a candidate reaches the target meter. Generic targets
/// (`decassilabo`, `10`) match on count alone; named patterns also
/// require their tonic scheme. `decassilabo_heroico` accepts any
/// 6-10 reading (including one classified sáfico/martelo, which also
/// realizes 6 and 10); sáfico requires 4-8-10; martelo, redondilhas
/// and the Alexandrine require the exact classification, which
/// already encodes their competing-tonic and caesura rules.
pub fn atinge_metro_alvo(candidata: &CandidataEscansao, alvo: &MetroAlvo) -> bool {
    let esc = &candidata.escansao;
    if esc.total_metricas != alvo.total {
        return false;
    }
    let tem = |posicoes: &[usize]| posicoes.iter().all(|p| esc.esquema_tonico.contains(p));
    match alvo.codigo.as_str() {
        "decassilabo_heroico" => tem(&[6, 10]),
        "decassilabo_safico" => tem(&[4, 8, 10]),
        "decassilabo_martelo"
        | "redondilha_maior"
        | "redondilha_menor"
        | "alexandrino_classico" => esc
            .classificacao
            .as_deref()
            .is_some_and(|rotulo| codigo_metro(rotulo) == alvo.codigo),
        _ => true,
    }
}

/// Index of the chosen candidate under a target meter: the lowest-cost
/// candidate reaching the target (candidates are pre-sorted, so the
/// first match wins and tie-breaking is the documented ordering).
/// `None` when no candidate reaches the target.
pub fn selecionar_por_metro_alvo(
    candidatas: &[CandidataEscansao],
    alvo: &MetroAlvo,
) -> Option<usize> {
    candidatas.iter().position(|c| atinge_metro_alvo(c, alvo))
}

/// Stanza-dominant meter: the modal metric count of the default
/// readings, when it is backed by at least two verses and strictly
/// beats every other count. Ties and single-verse stanzas have no
/// dominant meter, so no suggestion is manufactured from noise.
pub fn metro_dominante(totais: &[usize]) -> Option<usize> {
    let mut contagens: std::collections::BTreeMap<usize, usize> = std::collections::BTreeMap::new();
    for total in totais {
        *contagens.entry(*total).or_insert(0) += 1;
    }
    let (dominante, votos) = contagens.iter().max_by_key(|(_, votos)| **votos)?;
    if *votos < 2 {
        return None;
    }
    if contagens
        .iter()
        .any(|(total, outros)| total != dominante && outros >= votos)
    {
        return None;
    }
    Some(*dominante)
}

/// Whether a verse is ambiguous under the chosen candidate: another
/// reading with a different metric count exists within
/// [`LIMIAR_CUSTO_AMBIGUIDADE`]. The selection reason in the contract
/// says how the ambiguity was resolved (target, dominant suggestion
/// or plain default); the flag only refuses to present the reading
/// as the sole fact the text supports.
pub fn eh_ambigua(candidatas: &[CandidataEscansao], escolhida: usize) -> bool {
    let total_escolhida = candidatas[escolhida].escansao.total_metricas;
    candidatas.iter().enumerate().any(|(i, c)| {
        i != escolhida
            && c.custo <= LIMIAR_CUSTO_AMBIGUIDADE
            && c.escansao.total_metricas != total_escolhida
    })
}
