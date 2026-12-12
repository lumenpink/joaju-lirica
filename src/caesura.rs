//! Canonical rhythmic caesura detection, absorbed from the lirica
//! interface (issue #28).
//!
//! A caesura is reported as the 1-based metric position after which the
//! canonical pause falls. Detection is deterministic and strictly
//! respects word boundaries: a pause is only claimed where a word
//! actually ends in the original verse.
//!
//! Characterization note: the position preferences were captured from
//! lirica's `detectar_cesuras` before the move. The one deliberate
//! change is that the verse classification is matched by stable meter
//! code ([`crate::classifier::codigo_metro`]) instead of by substring
//! of the Portuguese label.

use crate::scansion::SilabaPoetica;

fn is_word_end(texto: &str, byte_pos: usize) -> bool {
    if byte_pos >= texto.len() {
        return true;
    }
    match texto[byte_pos..].chars().next() {
        Some(c) => !c.is_alphabetic() && c != '\'',
        None => true,
    }
}

fn ends_word_at(original: &str, silabas: &[SilabaPoetica], posicao: usize) -> bool {
    silabas
        .iter()
        .find(|s| s.numero_metrico == Some(posicao))
        .is_some_and(|s| is_word_end(original, s.span.end))
}

/// Detects canonical caesuras in long verses (decasyllables and
/// dodecasyllables). Shorter verses have no canonical caesura and
/// return an empty list.
///
/// Preferences, in order:
/// - Sapphic decasyllable: pause after the 4th metric syllable, else 5th.
/// - Heroic/other decasyllable: after the 6th; failing a word boundary
///   there, after the 4th/5th when a tonic falls on the 4th (the first
///   hemistich), else after the 7th.
/// - Alexandrine/dodecasyllable: after the 6th, else 7th.
///
/// `codigo_metro` is the stable classification code (e.g.
/// `"decassilabo_safico"`); pass `None` when unclassified.
pub fn detectar_cesuras(
    original: &str,
    silabas: &[SilabaPoetica],
    total_metricas: usize,
    tonicas: &[usize],
    codigo_metro: Option<&str>,
) -> Vec<usize> {
    let mut cesuras = Vec::new();
    match total_metricas {
        10 => {
            let eh_safico = codigo_metro == Some("decassilabo_safico")
                || (tonicas.contains(&4) && (tonicas.contains(&8) || !tonicas.contains(&6)));
            if eh_safico {
                if ends_word_at(original, silabas, 4) {
                    cesuras.push(4);
                } else if ends_word_at(original, silabas, 5) {
                    cesuras.push(5);
                }
            } else if ends_word_at(original, silabas, 6) {
                cesuras.push(6);
            } else if tonicas.contains(&4) {
                if ends_word_at(original, silabas, 4) {
                    cesuras.push(4);
                } else if ends_word_at(original, silabas, 5) {
                    cesuras.push(5);
                }
            } else if ends_word_at(original, silabas, 7) {
                cesuras.push(7);
            }
        }
        12 => {
            if ends_word_at(original, silabas, 6) {
                cesuras.push(6);
            } else if ends_word_at(original, silabas, 7) {
                cesuras.push(7);
            }
        }
        _ => {}
    }
    cesuras
}
