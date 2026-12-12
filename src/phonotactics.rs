//! Phonotactic utilities and character-level classifications for Portuguese.

/// Normalizes a character to lowercase.
#[inline]
pub fn to_lower(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

/// Checks whether a character is a Portuguese vowel (accented or unaccented).
#[inline]
pub fn is_vowel(c: char) -> bool {
    matches!(
        to_lower(c),
        'a' | 'e'
            | 'i'
            | 'o'
            | 'u'
            | 'á'
            | 'é'
            | 'í'
            | 'ó'
            | 'ú'
            | 'â'
            | 'ê'
            | 'ô'
            | 'ã'
            | 'õ'
            | 'à'
            | 'ü'
    )
}

/// Checks whether a character has an explicit graphic accent (acute, circumflex, or tilde).
#[inline]
pub fn is_accented_vowel(c: char) -> bool {
    matches!(
        to_lower(c),
        'á' | 'é' | 'í' | 'ó' | 'ú' | 'â' | 'ê' | 'ô' | 'ã' | 'õ' | 'à' | 'ü'
    )
}

/// Checks whether a character carries an acute or circumflex accent.
#[inline]
pub fn is_acute_or_circumflex(c: char) -> bool {
    matches!(to_lower(c), 'á' | 'é' | 'í' | 'ó' | 'ú' | 'â' | 'ê' | 'ô')
}

/// Checks whether a character carries a tilde accent.
#[inline]
pub fn is_tilde(c: char) -> bool {
    matches!(to_lower(c), 'ã' | 'õ')
}

/// Returns the canonical vowel timbre ('a', 'e', 'i', 'o', 'u') or None if not a vowel.
#[inline]
pub fn timbre_vocalico(c: char) -> Option<char> {
    match to_lower(c) {
        'a' | 'á' | 'à' | 'ã' | 'â' => Some('a'),
        'e' | 'é' | 'ê' => Some('e'),
        'i' | 'í' => Some('i'),
        'o' | 'ó' | 'ô' | 'õ' => Some('o'),
        'u' | 'ú' | 'ü' => Some('u'),
        _ => None,
    }
}

/// Checks whether a character acts as a semivowel (`i` or `u` unaccented).
#[inline]
pub fn is_semivowel(c: char) -> bool {
    matches!(to_lower(c), 'i' | 'u')
}

/// Checks whether a character is a strong/low vowel (`a`, `e`, `o` or accented variants).
#[inline]
pub fn is_strong_vowel(c: char) -> bool {
    matches!(
        to_lower(c),
        'a' | 'e' | 'o' | 'á' | 'é' | 'ó' | 'â' | 'ê' | 'ô' | 'ã' | 'õ' | 'à'
    )
}

/// Checks if two adjacent consonants form an inseparable onset cluster.
#[inline]
pub fn is_inseparable_onset(c1: char, c2: char) -> bool {
    let c1 = to_lower(c1);
    let c2 = to_lower(c2);
    matches!((c1, c2), ('c', 'h') | ('l', 'h') | ('n', 'h'))
        || (matches!(c1, 'b' | 'c' | 'd' | 'f' | 'g' | 'p' | 't' | 'v') && matches!(c2, 'l' | 'r'))
}

/// Checks if a lowercase word is an unstressed monosyllable (clitic).
pub fn is_unstressed_monosyllable(word: &str) -> bool {
    matches!(
        word.to_lowercase().as_str(),
        "o" | "a"
            | "os"
            | "as"
            | "à"
            | "às"
            | "dum"
            | "duns"
            | "num"
            | "nuns"
            | "ao"
            | "aos"
            | "um"
            | "uns"
            | "de"
            | "do"
            | "da"
            | "dos"
            | "das"
            | "em"
            | "no"
            | "na"
            | "nos"
            | "nas"
            | "por"
            | "pelo"
            | "pela"
            | "pelos"
            | "pelas"
            | "com"
            | "sem"
            | "sob"
            | "para"
            | "pra"
            | "pras"
            | "pro"
            | "pros"
            | "me"
            | "te"
            | "se"
            | "lhe"
            | "lhes"
            | "vos"
            | "que"
            | "e"
            | "mas"
            | "ou"
            | "como"
    )
}

/// Checks if a lowercase word is an unstressed polysyllabic function word
/// (preposition or conjunction) that carries no metric prominence.
pub fn is_unstressed_function_word(word: &str) -> bool {
    matches!(
        word.to_lowercase().as_str(),
        "para"
            | "pelo"
            | "pela"
            | "pelos"
            | "pelas"
            | "sobre"
            | "entre"
            | "desde"
            | "contra"
            | "perante"
            | "mediante"
            | "durante"
            | "conforme"
            | "ante"
            | "como"
    )
}

/// Checks if a word belongs to a closed function class (article,
/// preposition, conjunction, pronoun, possessive, demonstrative or
/// quantifier) rather than the open lexical classes. Used by the sinalefa
/// rules: an unstressed final syllable of a lexical word before a tonic
/// lexical syllable defaults to hiatus, while function words fuse
/// (`que‿arde`, `minha‿alma`). This says nothing about stress: `minha`
/// keeps its lexical tonic, it just behaves as a function word at the
/// word boundary.
pub fn is_function_word(word: &str) -> bool {
    let lower = word.to_lowercase();
    is_unstressed_monosyllable(&lower)
        || is_unstressed_function_word(&lower)
        || matches!(
            lower.as_str(),
            // Personal, possessive and demonstrative pronouns
            "eu" | "tu"
                | "ele"
                | "ela"
                | "eles"
                | "elas"
                | "nós"
                | "vós"
                | "meu"
                | "minha"
                | "meus"
                | "minhas"
                | "teu"
                | "tua"
                | "teus"
                | "tuas"
                | "seu"
                | "sua"
                | "seus"
                | "suas"
                | "nosso"
                | "nossa"
                | "nossos"
                | "nossas"
                | "vosso"
                | "vossa"
                | "vossos"
                | "vossas"
                | "este"
                | "esta"
                | "estes"
                | "estas"
                | "esse"
                | "essa"
                | "esses"
                | "essas"
                | "aquele"
                | "aquela"
                | "aqueles"
                | "aquelas"
                | "isto"
                | "isso"
                | "aquilo"
                // Indefinites and quantifiers
                | "todo"
                | "toda"
                | "todos"
                | "todas"
                | "outro"
                | "outra"
                | "outros"
                | "outras"
                | "mesmo"
                | "mesma"
                | "mesmos"
                | "mesmas"
                | "cada"
                | "algum"
                | "alguma"
                | "alguns"
                | "algumas"
                | "nenhum"
                | "nenhuma"
                | "qualquer"
                | "quaisquer"
                | "muito"
                | "muita"
                | "muitos"
                | "muitas"
                | "pouco"
                | "pouca"
                | "tanto"
                | "tanta"
                | "quanto"
                | "quanta"
                // Conjunctions, relative words and boundary adverbs
                | "porque"
                | "embora"
                | "quando"
                | "onde"
                | "enquanto"
                | "logo"
                | "então"
                | "assim"
                | "já"
                | "também"
                | "quem"
                | "qual"
                | "quais"
                | "cujo"
                | "cuja"
                | "cujos"
                | "cujas"
        )
}

/// Checks if a word is an atonic preposition (or preposition+article
/// contraction). A three-vowel chain headed by one fuses even when the
/// third nucleus is atonic (`para‿o‿Amor`), unlike conjunction-headed
/// chains, which keep the classical dialefa (`como | o acidente`).
pub fn is_atonic_preposition(word: &str) -> bool {
    matches!(
        word.to_lowercase().as_str(),
        "de" | "do"
            | "da"
            | "dos"
            | "das"
            | "em"
            | "no"
            | "na"
            | "nos"
            | "nas"
            | "por"
            | "pelo"
            | "pela"
            | "pelos"
            | "pelas"
            | "para"
            | "pra"
            | "pras"
            | "pro"
            | "pros"
            | "com"
            | "sem"
            | "sob"
            | "ao"
            | "aos"
            | "à"
            | "às"
            | "dum"
            | "duns"
            | "num"
            | "nuns"
    )
}
