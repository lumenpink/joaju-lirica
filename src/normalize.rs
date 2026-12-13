//! Input normalization (issue #31): every public entry point runs
//! text through [`normalizar_entrada`] before any processing, so
//! NFD-decomposed accents and typographic apostrophes behave exactly
//! like their NFC / ASCII equivalents.
//!
//! Normalization is deliberately dependency-free and scoped to what
//! Portuguese verse needs: canonical composition of Latin base letters
//! with the combining marks used in Portuguese orthography (acute,
//! grave, circumflex, tilde, diaeresis, cedilla) plus folding of
//! typographic apostrophes (`’`, `‘`, `ʼ`, `′`) to ASCII `'`, which
//! the tokenizer treats as an elision apostrophe inside a word.
//! Combining marks outside that table are preserved as-is.
//!
//! Byte spans reported by the engine refer to the *normalized* text.
//! Poem-level APIs store the normalized line as the original line, so
//! slicing it with a syllable span always yields the syllable source.

/// Composes a Latin base letter with a combining mark when the pair
/// has a precomposed form in Portuguese orthography.
fn compor(base: char, marca: char) -> Option<char> {
    Some(match (base, marca) {
        ('a', '\u{0301}') => 'á',
        ('a', '\u{0300}') => 'à',
        ('a', '\u{0302}') => 'â',
        ('a', '\u{0303}') => 'ã',
        ('a', '\u{0308}') => 'ä',
        ('e', '\u{0301}') => 'é',
        ('e', '\u{0300}') => 'è',
        ('e', '\u{0302}') => 'ê',
        ('e', '\u{0308}') => 'ë',
        ('i', '\u{0301}') => 'í',
        ('i', '\u{0300}') => 'ì',
        ('i', '\u{0302}') => 'î',
        ('i', '\u{0308}') => 'ï',
        ('o', '\u{0301}') => 'ó',
        ('o', '\u{0300}') => 'ò',
        ('o', '\u{0302}') => 'ô',
        ('o', '\u{0303}') => 'õ',
        ('o', '\u{0308}') => 'ö',
        ('u', '\u{0301}') => 'ú',
        ('u', '\u{0300}') => 'ù',
        ('u', '\u{0302}') => 'û',
        ('u', '\u{0308}') => 'ü',
        ('y', '\u{0301}') => 'ý',
        ('y', '\u{0308}') => 'ÿ',
        ('c', '\u{0327}') => 'ç',
        ('n', '\u{0303}') => 'ñ',
        ('A', '\u{0301}') => 'Á',
        ('A', '\u{0300}') => 'À',
        ('A', '\u{0302}') => 'Â',
        ('A', '\u{0303}') => 'Ã',
        ('A', '\u{0308}') => 'Ä',
        ('E', '\u{0301}') => 'É',
        ('E', '\u{0300}') => 'È',
        ('E', '\u{0302}') => 'Ê',
        ('E', '\u{0308}') => 'Ë',
        ('I', '\u{0301}') => 'Í',
        ('I', '\u{0300}') => 'Ì',
        ('I', '\u{0302}') => 'Î',
        ('I', '\u{0308}') => 'Ï',
        ('O', '\u{0301}') => 'Ó',
        ('O', '\u{0300}') => 'Ò',
        ('O', '\u{0302}') => 'Ô',
        ('O', '\u{0303}') => 'Õ',
        ('O', '\u{0308}') => 'Ö',
        ('U', '\u{0301}') => 'Ú',
        ('U', '\u{0300}') => 'Ù',
        ('U', '\u{0302}') => 'Û',
        ('U', '\u{0308}') => 'Ü',
        ('Y', '\u{0301}') => 'Ý',
        ('C', '\u{0327}') => 'Ç',
        ('N', '\u{0303}') => 'Ñ',
        _ => return None,
    })
}

fn eh_marca_combinante(c: char) -> bool {
    matches!(
        c,
        '\u{0300}' | '\u{0301}' | '\u{0302}' | '\u{0303}' | '\u{0308}' | '\u{0327}'
    )
}

/// Normalizes input text before processing: folds typographic
/// apostrophes to `'` and composes NFD-decomposed Latin accents into
/// their precomposed (NFC) form. Idempotent; NFC input without
/// typographic apostrophes is returned unchanged.
pub fn normalizar_entrada(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    for c in texto.chars() {
        let c = match c {
            '\u{2019}' | '\u{2018}' | '\u{02BC}' | '\u{2032}' => '\'',
            outro => outro,
        };
        if eh_marca_combinante(c) {
            if let Some(base) = saida.chars().last() {
                if let Some(composto) = compor(base, c) {
                    saida.truncate(saida.len() - base.len_utf8());
                    saida.push(composto);
                    continue;
                }
            }
        }
        saida.push(c);
    }
    saida
}

#[cfg(test)]
mod tests {
    use super::normalizar_entrada;

    #[test]
    fn nfd_composes_to_nfc() {
        assert_eq!(normalizar_entrada("corac\u{0327}a\u{0303}o"), "coração");
        assert_eq!(normalizar_entrada("E\u{0301} fogo"), "É fogo");
        assert_eq!(normalizar_entrada("sa\u{0301}bia"), "sábia");
    }

    #[test]
    fn typographic_apostrophe_folds() {
        assert_eq!(normalizar_entrada("d\u{2019}água"), "d'água");
        assert_eq!(normalizar_entrada("minh\u{02BC}alma"), "minh'alma");
    }

    #[test]
    fn idempotent_on_nfc() {
        let s = "Amor é fogo que arde sem se ver";
        assert_eq!(normalizar_entrada(s), s);
        assert_eq!(
            normalizar_entrada(&normalizar_entrada("corac\u{0327}a\u{0303}o")),
            "coração"
        );
    }
}
