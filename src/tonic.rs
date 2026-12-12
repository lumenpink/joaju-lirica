//! Lexical stress and tonic detection for Portuguese words.

use crate::phonotactics::*;
use std::ops::Range;

/// Enclitic/mesoclitic pronoun segments that never carry the word stress.
pub(crate) const CLITIC_SEGMENTS: &[&str] = &[
    "me", "te", "se", "lhe", "lhes", "nos", "vos", "o", "a", "os", "as", "lo", "la", "los", "las",
    "no", "na", "nas",
];

/// Future/conditional endings used in mesoclisis (`dir-lhe-ei`, `falar-te-ia`).
/// In mesoclisis the stress falls on this ending, not on the stem.
const MESOCLITIC_ENDINGS: &[&str] = &[
    "ei", "ás", "á", "emos", "eis", "ão", "ia", "ias", "íamos", "íeis", "iam",
];

/// Identifies the index of the tonic syllable within a list of syllables, or `None` if
/// the word is an atonic clitic monosyllable or an unstressed function word.
pub fn descobrir_tonica(silabas: &[(String, Range<usize>)], palavra_limpa: &str) -> Option<usize> {
    if silabas.is_empty() {
        return None;
    }

    // 0. Explicit atonic marker prefix '~' (e.g. "~de", "~fogo") forces all syllables to be atonic
    if palavra_limpa.starts_with('~') {
        return None;
    }

    // 1. Explicit manual stress marker: an apostrophe right after a vowel
    // (e.g. "que'", "a'mor", "fogo'"). An apostrophe after a consonant is the
    // poetic elision spelling ("p'ra", "minh'alma", "n'alma", "d'água") and
    // must not be read as a stress mark; "qu'"/"gu'" before a vowel is also
    // elision ("qu'estrela"), not a marker.
    if let Some(idx) = manual_stress_index(silabas) {
        return Some(idx);
    }

    // 2. Hyphenated clitics: stress is computed on the verb form, never on
    // the pronoun. Enclisis stresses the base ("fala-me" -> FA-, "guia-me"
    // -> GUI-); mesoclisis stresses the future/conditional ending
    // ("dir-lhe-ei" -> -EI, "falar-te-ia" -> -I-a).
    let segments: Vec<&str> = palavra_limpa.split('-').filter(|s| !s.is_empty()).collect();
    if segments.len() >= 2 {
        if let Some(ranges) = segment_syllable_ranges(silabas, &segments) {
            let lower: Vec<String> = segments.iter().map(|s| s.to_lowercase()).collect();

            let is_mesoclisis = segments.len() == 3
                && CLITIC_SEGMENTS.contains(&lower[1].as_str())
                && MESOCLITIC_ENDINGS.contains(&lower[2].as_str());
            if is_mesoclisis {
                let (start, end) = ranges[2];
                return tonic_in_word(&silabas[start..end], &lower[2]).map(|i| start + i);
            }

            // Trailing clitic segment(s): "fala-me", "cantando-lhe", "dá-me-o".
            let mut base_segments = segments.len();
            while base_segments > 1 && CLITIC_SEGMENTS.contains(&lower[base_segments - 1].as_str())
            {
                base_segments -= 1;
            }
            if base_segments < segments.len() {
                let end = ranges[base_segments - 1].1;
                let base_word: String = lower[..base_segments].concat();
                return tonic_in_word(&silabas[..end], &base_word);
            }
        }
    }

    // 3. Plain word (including hyphenated compounds such as "guarda-chuva").
    let clean_lower: String = palavra_limpa
        .to_lowercase()
        .chars()
        .filter(|&c| c != '\'' && c != '-')
        .collect();
    tonic_in_word(silabas, &clean_lower)
}

/// Finds a manual stress marker apostrophe, distinguishing it from the
/// elision apostrophe of poetic spelling.
fn manual_stress_index(silabas: &[(String, Range<usize>)]) -> Option<usize> {
    for (idx, (text, _)) in silabas.iter().enumerate() {
        let chars: Vec<char> = text.chars().collect();
        for (pos, &c) in chars.iter().enumerate() {
            if c != '\'' {
                continue;
            }
            // Character before the apostrophe, possibly in the previous syllable.
            let prev = if pos > 0 {
                Some(chars[pos - 1])
            } else if idx > 0 {
                silabas[idx - 1].0.chars().last()
            } else {
                None
            };
            let prev_prev = if pos > 1 { Some(chars[pos - 2]) } else { None };
            // Character after the apostrophe, possibly in the next syllable.
            let next = if pos + 1 < chars.len() {
                Some(chars[pos + 1])
            } else if idx + 1 < silabas.len() {
                silabas[idx + 1].0.chars().next()
            } else {
                None
            };

            let Some(prev) = prev else { continue };
            if !is_vowel(prev) {
                continue; // Elision after a consonant: p'ra, minh'alma, d'água.
            }
            // "qu'"/"gu'" before a vowel elides the pronoun/conjunction
            // ("qu'estrela"); it is not a stress mark on the mute 'u'.
            if to_lower(prev) == 'u'
                && matches!(prev_prev.map(to_lower), Some('q' | 'g'))
                && next.is_some_and(is_vowel)
            {
                continue;
            }
            return Some(idx);
        }
    }
    None
}

/// Maps each hyphen-separated segment to its syllable index range by
/// consuming syllable text character by character. Returns `None` when the
/// syllable texts do not add up to the segments, so the caller can fall
/// back to whole-word rules.
fn segment_syllable_ranges(
    silabas: &[(String, Range<usize>)],
    segments: &[&str],
) -> Option<Vec<(usize, usize)>> {
    let mut ranges = Vec::with_capacity(segments.len());
    let mut syllable_idx = 0;
    for segment in segments {
        let segment_chars = segment.chars().filter(|&c| c != '-').count();
        let start = syllable_idx;
        let mut consumed = 0;
        while consumed < segment_chars {
            let (text, _) = silabas.get(syllable_idx)?;
            consumed += text.chars().filter(|&c| c != '-').count();
            syllable_idx += 1;
        }
        if consumed != segment_chars {
            return None;
        }
        ranges.push((start, syllable_idx));
    }
    if syllable_idx != silabas.len() {
        return None;
    }
    Some(ranges)
}

/// Tonic index inside a single (non-clitic) word form, given its syllables
/// and its lowercase text without apostrophes or hyphens.
fn tonic_in_word(silabas: &[(String, Range<usize>)], clean_lower: &str) -> Option<usize> {
    if silabas.is_empty() {
        return None;
    }

    // Unstressed function words carry no metric prominence, even when they
    // are polysyllabic ("para", "pelo", "sobre", "entre"). This is a
    // context-free approximation: verb homographs ("ele para") lose their
    // lexical stress, which the manual marker can restore ("pa'ra").
    if is_unstressed_function_word(clean_lower) {
        return None;
    }

    // Explicit acute or circumflex accent takes absolute precedence.
    for (idx, (s, _)) in silabas.iter().enumerate() {
        if s.chars().any(is_acute_or_circumflex) {
            return Some(idx);
        }
    }

    // Explicit tilde accent.
    for (idx, (s, _)) in silabas.iter().enumerate() {
        if s.chars().any(is_tilde) {
            return Some(idx);
        }
    }

    // Monosyllables without graphic accent.
    if silabas.len() == 1 {
        return if is_unstressed_monosyllable(clean_lower) {
            None
        } else {
            Some(0)
        };
    }

    // Regular termination rules for unaccented polysyllables.
    let paroxitona = clean_lower.ends_with('a')
        || clean_lower.ends_with("as")
        || clean_lower.ends_with('e')
        || clean_lower.ends_with("es")
        || clean_lower.ends_with('o')
        || clean_lower.ends_with("os")
        || clean_lower.ends_with("em")
        || clean_lower.ends_with("ens")
        || clean_lower.ends_with("am");

    if paroxitona {
        Some(silabas.len() - 2)
    } else {
        Some(silabas.len() - 1)
    }
}
