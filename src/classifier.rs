//! Rhythm classification and traditional Portuguese meter identification.
//!
//! Classification scores tonic patterns instead of subset matching: a named
//! meter must present all of its required tonic positions and none of its
//! competing ones. This keeps Camões sonnet verses such as
//! `Amor é fogo que arde sem se ver` ([2, 3, 4, 6, 10]) and
//! `Transforma-se o amador na cousa amada` ([3, 6, 8, 10]) out of the
//! Martelo label, which is reserved for the 3-6-10 pattern without
//! competing tonics on 2, 4, 5 or 8. The 5th position vetoes Martelo
//! because heroic verses such as Camões' `É querer estar preso por
//! vontade` (tonics 1-3-5-6-10) carry a secondary stress right before
//! the 6th-syllable tonic, which a true martelo never does.

/// A named tonic pattern: required positions, competing positions that
/// disqualify the pattern, and the label awarded when it wins.
struct TonicPattern {
    label: &'static str,
    required: &'static [usize],
    competing: &'static [usize],
}

impl TonicPattern {
    /// Score of this pattern against a tonic scheme, or `None` when the
    /// scheme does not realize the pattern at all (a required tonic is
    /// missing or a competing tonic is present). More specific patterns
    /// (more required positions) outscore generic ones; extra tonics
    /// outside the pattern are mildly penalized.
    fn score(&self, esquema_tonico: &[usize]) -> Option<i32> {
        if !self.required.iter().all(|p| esquema_tonico.contains(p)) {
            return None;
        }
        if self.competing.iter().any(|p| esquema_tonico.contains(p)) {
            return None;
        }
        let extra = esquema_tonico
            .iter()
            .filter(|p| !self.required.contains(p))
            .count() as i32;
        Some(10 * self.required.len() as i32 - extra)
    }
}

const DECASYLLABLE_PATTERNS: &[TonicPattern] = &[
    TonicPattern {
        label: "Decassílabo Martelo",
        required: &[3, 6, 10],
        competing: &[2, 4, 5, 8],
    },
    TonicPattern {
        label: "Decassílabo Sáfico",
        required: &[4, 8, 10],
        competing: &[6],
    },
    TonicPattern {
        label: "Decassílabo Heroico",
        required: &[6, 10],
        competing: &[],
    },
];

/// Classifies a verse according to its metric syllable count and tonic scheme.
///
/// Without word-boundary information an Alexandrine cannot be confirmed
/// (it requires a caesura after the 6th syllable), so 12-syllable verses
/// are reported as `Dodecassílabo` here; use
/// [`classificar_ritmo_com_fronteiras`] when boundaries are known.
pub fn classificar_ritmo(total_metricas: usize, esquema_tonico: &[usize]) -> Option<String> {
    classificar_ritmo_com_fronteiras(total_metricas, esquema_tonico, &[])
}

/// Classifies a verse given its metric count, tonic scheme and the metric
/// positions that end a word (`fronteiras_palavra`, 1-based). The word
/// boundaries let the Alexandrine require a caesura with a word boundary
/// after the 6th metric syllable, on top of tonics on 6 and 12.
pub fn classificar_ritmo_com_fronteiras(
    total_metricas: usize,
    esquema_tonico: &[usize],
    fronteiras_palavra: &[usize],
) -> Option<String> {
    if total_metricas == 0 {
        return None;
    }

    let class = match total_metricas {
        1 => "Monossílabo",
        2 => "Dissílabo",
        3 => "Trissílabo",
        4 => "Tetrassílabo",
        5 => {
            // Redondilha menor: closing tonic on 5 supported by a tonic on
            // 2 or 3. A bare pentasyllable is just that.
            if esquema_tonico.contains(&5)
                && (esquema_tonico.contains(&2) || esquema_tonico.contains(&3))
            {
                "Redondilha Menor"
            } else {
                "Pentassílabo"
            }
        }
        6 => "Hexassílabo",
        7 => {
            // Redondilha maior: closing tonic on 7 with trochaic support
            // (another tonic on an odd position: 1, 3 or 5).
            let odd_support = [1, 3, 5].iter().any(|p| esquema_tonico.contains(p));
            if esquema_tonico.contains(&7) && odd_support {
                "Redondilha Maior"
            } else {
                "Heptassílabo"
            }
        }
        8 => "Octossílabo",
        9 => "Eneassílabo",
        10 => DECASYLLABLE_PATTERNS
            .iter()
            .filter_map(|pattern| pattern.score(esquema_tonico).map(|s| (s, pattern.label)))
            .max_by_key(|(score, _)| *score)
            .map(|(_, label)| label)
            .unwrap_or("Decassílabo"),
        11 => "Hendecassílabo",
        12 => {
            // Alexandrine: two hexasyllabic hemistichs, tonics on 6 and 12
            // and a caesura, i.e. a word boundary after the 6th syllable.
            if esquema_tonico.contains(&6)
                && esquema_tonico.contains(&12)
                && fronteiras_palavra.contains(&6)
            {
                "Alexandrino Clássico"
            } else {
                "Dodecassílabo"
            }
        }
        _ => "Forma Livre",
    };

    Some(class.to_string())
}

/// Returns a distinctive Unicode icon for a given metric classification.
pub fn icone_metro(classificacao: &str) -> &'static str {
    match classificacao {
        "Decassílabo Heroico" => "⚔️",
        "Decassílabo Sáfico" => "🏛️",
        "Decassílabo Martelo" => "🔨",
        "Decassílabo" => "📜",
        "Redondilha Maior" => "🌿",
        "Redondilha Menor" => "🍃",
        "Alexandrino Clássico" => "👑",
        "Dodecassílabo" => "⚜️",
        "Octossílabo" => "🎵",
        "Eneassílabo" => "🌊",
        "Hendecassílabo" => "🕊️",
        _ => "🪶",
    }
}

/// Stable machine-readable code for a metric classification label.
///
/// Codes are part of the JSON contract (see `docs/json-contract.md`):
/// they never change spelling within a schema major version, unlike the
/// Portuguese display labels. Unknown labels map to `"forma_livre"`.
pub fn codigo_metro(classificacao: &str) -> &'static str {
    match classificacao {
        "Monossílabo" => "monossilabo",
        "Dissílabo" => "dissilabo",
        "Trissílabo" => "trissilabo",
        "Tetrassílabo" => "tetrassilabo",
        "Pentassílabo" => "pentassilabo",
        "Redondilha Menor" => "redondilha_menor",
        "Hexassílabo" => "hexassilabo",
        "Heptassílabo" => "heptassilabo",
        "Redondilha Maior" => "redondilha_maior",
        "Octossílabo" => "octossilabo",
        "Eneassílabo" => "eneassilabo",
        "Decassílabo" => "decassilabo",
        "Decassílabo Heroico" => "decassilabo_heroico",
        "Decassílabo Sáfico" => "decassilabo_safico",
        "Decassílabo Martelo" => "decassilabo_martelo",
        "Hendecassílabo" => "hendecassilabo",
        "Dodecassílabo" => "dodecassilabo",
        "Alexandrino Clássico" => "alexandrino_classico",
        _ => "forma_livre",
    }
}
