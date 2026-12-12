//! Identification and detachment of enclitic and mesoclitic pronouns.

const CLITICOS: &[&str] = &[
    "me", "te", "se", "lhe", "lhes", "nos", "vos", "o", "a", "os", "as", "lo", "la", "los", "las",
    "no", "na", "nos", "nas",
];

/// Future/conditional endings that follow the pronoun in mesoclisis
/// (`dir-lhe-ei`, `falar-te-ia`).
const MESOCLITIC_ENDINGS: &[&str] = &[
    "ei", "ás", "á", "emos", "eis", "ão", "ia", "ias", "íamos", "íeis", "iam",
];

/// Detaches an enclitic or mesoclitic pronoun from a verb form, normalizing
/// the base. Returns `(normalized_base, Some(clitic), true)` or
/// `(original_word, None, false)`.
///
/// Mesoclisis (`dir-lhe-ei`) is detached by removing the middle pronoun and
/// rejoining stem and ending (`direi`, normalized to the lemma `dizer`).
pub fn descolar_enclise(palavra: &str) -> (String, Option<String>, bool) {
    let lower = palavra.to_lowercase();
    let parts: Vec<&str> = lower.split('-').collect();

    if parts.len() < 2 {
        return (palavra.to_string(), None, false);
    }

    // Mesoclisis: stem + clitic + future/conditional ending.
    if parts.len() == 3 && CLITICOS.contains(&parts[1]) && MESOCLITIC_ENDINGS.contains(&parts[2]) {
        let rejoined = format!("{}{}", parts[0], parts[2]);
        let base_normalizada = normalizar_radical_verbal(&rejoined);
        return (base_normalizada, Some(parts[1].to_string()), true);
    }

    let clitico = parts.last().unwrap();
    if !CLITICOS.contains(clitico) {
        return (palavra.to_string(), None, false);
    }

    let prefixo = parts[..parts.len() - 1].join("-");
    let base_normalizada = normalizar_radical_verbal(&prefixo);

    (base_normalizada, Some((*clitico).to_string()), true)
}

fn normalizar_radical_verbal(radical: &str) -> String {
    // Frequent irregular forms and lemmas, including the rejoined
    // mesoclitic futures of dizer/fazer/trazer.
    match radical {
        "diz" | "direi" | "diria" | "dirás" | "dirá" | "diremos" | "direis" | "dirão" => {
            return "dizer".to_string()
        }
        "faz" | "farei" | "faria" | "farás" | "fará" | "faremos" | "fareis" | "farão" => {
            return "fazer".to_string()
        }
        "trarei" | "traria" | "trarás" | "trará" | "traremos" | "trareis" | "trarão" => {
            return "trazer".to_string()
        }
        "tem" => return "ter".to_string(),
        "vai" => return "ir".to_string(),
        "vê" => return "ver".to_string(),
        "dá" => return "dar".to_string(),
        "pô" | "pô-lo" => return "pôr".to_string(),
        _ => {}
    }

    // Apocope of r/s/z before lo/la/los/las leaves a stressed final vowel
    // that maps back to the infinitive ending.
    if radical.ends_with('á') {
        let mut s = radical[..radical.len() - 'á'.len_utf8()].to_string();
        s.push_str("ar");
        return s;
    }
    if radical.ends_with('ê') {
        let mut s = radical[..radical.len() - 'ê'.len_utf8()].to_string();
        s.push_str("er");
        return s;
    }
    if radical.ends_with('í') {
        let mut s = radical[..radical.len() - 'í'.len_utf8()].to_string();
        s.push_str("ir");
        return s;
    }

    radical.to_string()
}
