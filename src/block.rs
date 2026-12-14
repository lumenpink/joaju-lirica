//! Parser for `lirica` code blocks and `%%` directives with dual-panel and Typst renderers.

use crate::rhyme::aplicar_esquemas_rima;
use crate::scansion::{escandir_verso_com_opcoes, EscansaoVerso};
use std::collections::HashMap;
use thiserror::Error;

/// Errors during lirica block parsing or processing.
#[derive(Error, Debug)]
pub enum LiricaError {
    /// The provided block contains no verse lines.
    #[error("Empty poem block")]
    EmptyBlock,
}

/// Output rendering format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ModoSaida {
    /// Human-readable dual-panel HedgeDoc style.
    #[default]
    Painel,
    /// Typst academic/typographical markup.
    Typst,
    /// Structured JSON data.
    Json,
    /// Plain text without annotations.
    Texto,
}

/// Configuration directives parsed from `%%` headers.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PoemaConfig {
    /// Poem title.
    pub titulo: Option<String>,
    /// Poem author.
    pub autor: Option<String>,
    /// Target meter expected (e.g. "decassilabo"). When it parses as
    /// a known meter, each verse's reading is the lowest-cost
    /// alternative reaching it (issue #30); unknown values keep the
    /// default reading here and warn on the JSON contract path.
    pub metro_alvo: Option<String>,
    /// Whether punctuation is elided instead of blocking sinalefa as a
    /// cesura (default: true, matching the canonical corpus configuration).
    pub elidir_pontuacao: bool,
    /// Whether rising diphthongs are treated as hiatuses (default: false).
    pub dierese_crescente: bool,
    /// Whether to terminate counting at the final tonic (Castilho rule, default: true).
    pub contagem_castilho: bool,
    /// Whether to extract and analyze end rhymes (default: true).
    pub analisar_rima: bool,
    /// Output mode.
    pub modo_saida: ModoSaida,
    /// Warnings about `%%` directive lines that could not be honored
    /// as written (issue #46): unknown keys, invalid values,
    /// duplicates and malformed lines. Empty when every directive
    /// was clean. User-facing messages, in Portuguese.
    #[cfg_attr(feature = "serde", serde(default))]
    pub avisos: Vec<String>,
}

impl Default for PoemaConfig {
    fn default() -> Self {
        Self {
            titulo: None,
            autor: None,
            metro_alvo: None,
            elidir_pontuacao: true,
            dierese_crescente: false,
            contagem_castilho: true,
            analisar_rima: true,
            modo_saida: ModoSaida::Painel,
            avisos: Vec::new(),
        }
    }
}

/// Represents a stanza (group of verses delimited by blank lines).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Estrofe {
    /// Zero-based index of the stanza.
    pub indice: usize,
    /// Scansion results for each verse in this stanza.
    pub versos: Vec<EscansaoVerso>,
    /// Raw original lines for this stanza.
    pub linhas_originais: Vec<String>,
    /// Consonant rhyme scheme of this stanza, labels restarted at "A"
    /// (e.g. "ABBA"); `None` when rhyme analysis is disabled.
    pub esquema_rima: Option<String>,
    /// Assonant (toante) rhyme scheme of this stanza; `None` when
    /// rhyme analysis is disabled.
    pub esquema_assonante: Option<String>,
}

/// Analyzed poem containing scansion results for each line and strophic layout.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Poema {
    /// Scansion results for each verse.
    pub versos: Vec<EscansaoVerso>,
    /// Raw original lines.
    pub linhas_originais: Vec<String>,
    /// Stanzas grouped by blank lines.
    pub estrofes: Vec<Estrofe>,
    /// Overall detected rhyme scheme across the whole poem, labels
    /// continuous across stanzas (e.g. "ABBAABBA"); `-` marks a verse
    /// with no extractable termination.
    pub esquema_rima: Option<String>,
    /// Consonant rhyme scheme per stanza, labels restarted at "A" in
    /// each stanza (issue #29). Empty when rhyme analysis is disabled.
    pub esquema_rima_por_estrofe: Vec<String>,
    /// Assonant (toante) rhyme scheme per stanza. Empty when rhyme
    /// analysis is disabled.
    pub esquema_assonante_por_estrofe: Vec<String>,
    /// Detailed morphological rhyme quality classification and audit trace.
    pub rimas_classificadas: Option<crate::morphology::RelatorioRimasPoema>,
}

/// Directive keys the block parser honors.
const DIRETIVAS_CONHECIDAS: &[&str] = &[
    "titulo",
    "title",
    "autor",
    "author",
    "metro",
    "elidir_pontuacao",
    "dierese_crescente",
    "regra_contagem",
    "contagem",
    "rima",
    "saida",
];

fn valor_booleano_valido(valor: &str) -> bool {
    matches!(
        valor.to_lowercase().as_str(),
        "true" | "1" | "sim" | "yes" | "false" | "0" | "nao" | "não" | "no"
    )
}

/// Records one `%%` directive line, appending a warning for anything
/// that cannot be honored as written (issue #46). Application
/// semantics are unchanged: an invalid boolean still reads as false,
/// an invalid count rule still keeps Castilho, an invalid output mode
/// still falls back to the panel, a duplicate still lets the later
/// value win — but none of it is silent anymore.
fn registrar_diretiva(
    directive_str: &str,
    directives: &mut HashMap<String, String>,
    vistos: &mut Vec<String>,
    avisos: &mut Vec<String>,
) {
    let Some((k, v)) = directive_str.split_once('=') else {
        if !directive_str.is_empty() {
            avisos.push(format!(
                "Diretiva malformada '%% {directive_str}': esperado chave=valor; ignorada."
            ));
        }
        return;
    };
    let chave = k.trim().to_lowercase();
    let valor = v.trim().trim_matches('"').trim_matches('\'').to_string();
    if !DIRETIVAS_CONHECIDAS.contains(&chave.as_str()) {
        avisos.push(format!("Diretiva desconhecida '%% {chave}': ignorada."));
    } else {
        match chave.as_str() {
            "elidir_pontuacao" | "dierese_crescente" | "rima" if !valor_booleano_valido(&valor) => {
                avisos.push(format!(
                    "Valor inválido '{valor}' para a diretiva '%% {chave}' (esperado verdadeiro ou falso): tratado como falso."
                ));
            }
            "regra_contagem" | "contagem"
                if !matches!(valor.to_lowercase().as_str(), "castilho" | "absoluta") =>
            {
                avisos.push(format!(
                    "Valor inválido '{valor}' para a diretiva '%% {chave}' (esperado 'castilho' ou 'absoluta'): regra de Castilho mantida."
                ));
            }
            "saida"
                if !matches!(
                    valor.to_lowercase().as_str(),
                    "painel" | "typst" | "json" | "texto"
                ) =>
            {
                avisos.push(format!(
                    "Valor inválido '{valor}' para a diretiva '%% saida' (esperado 'painel', 'typst', 'json' ou 'texto'): painel mantido."
                ));
            }
            _ => {}
        }
    }
    if vistos.contains(&chave) {
        avisos.push(format!(
            "Diretiva '%% {chave}' repetida: o último valor vale."
        ));
    }
    vistos.push(chave.clone());
    directives.insert(chave, valor);
}

/// Scans the `%%` directive lines of a block and returns one warning
/// per directive that cannot be honored as written (issue #46):
/// unknown keys, invalid values, duplicates and malformed lines.
/// Used by the JSON contract, whose input text may carry directive
/// lines it otherwise ignores.
pub fn avisos_diretivas(bloco: &str) -> Vec<String> {
    let mut directives = HashMap::new();
    let mut vistos = Vec::new();
    let mut avisos = Vec::new();
    for raw_line in bloco.lines() {
        let line_norm = crate::normalize::normalizar_entrada(raw_line);
        let trimmed = line_norm.trim();
        if trimmed.starts_with("%%") {
            registrar_diretiva(
                trimmed.trim_start_matches('%').trim(),
                &mut directives,
                &mut vistos,
                &mut avisos,
            );
        }
    }
    avisos
}

/// Parses a `lirica` block containing optional `%%` headers followed by verses.
pub fn parse_lirica_block(bloco: &str) -> Result<(PoemaConfig, Poema), LiricaError> {
    let mut directives = HashMap::new();
    let mut chaves_vistas: Vec<String> = Vec::new();
    let mut avisos_diretivas_parse: Vec<String> = Vec::new();
    let mut verse_lines = Vec::new();
    let mut stanza_lines: Vec<Vec<String>> = Vec::new();
    let mut current_stanza: Vec<String> = Vec::new();

    for raw_line in bloco.lines() {
        // Issue #31: normalize before processing; stored original
        // lines are the normalized ones, so spans slice them.
        let line_norm = crate::normalize::normalizar_entrada(raw_line);
        let line = line_norm.as_str();
        let trimmed = line.trim();
        if trimmed.starts_with("%%") {
            registrar_diretiva(
                trimmed.trim_start_matches('%').trim(),
                &mut directives,
                &mut chaves_vistas,
                &mut avisos_diretivas_parse,
            );
        } else if trimmed.is_empty() {
            if !current_stanza.is_empty() {
                stanza_lines.push(current_stanza);
                current_stanza = Vec::new();
            }
        } else {
            verse_lines.push(line.to_string());
            current_stanza.push(line.to_string());
        }
    }
    if !current_stanza.is_empty() {
        stanza_lines.push(current_stanza);
    }

    // Issue #31: an empty or directive-only block is an error, never
    // a silently empty poem.
    if verse_lines.is_empty() {
        return Err(LiricaError::EmptyBlock);
    }

    let mut config = PoemaConfig::default();

    if let Some(t) = directives.get("titulo").or_else(|| directives.get("title")) {
        config.titulo = Some(t.clone());
    }
    if let Some(a) = directives.get("autor").or_else(|| directives.get("author")) {
        config.autor = Some(a.clone());
    }
    if let Some(m) = directives.get("metro") {
        config.metro_alvo = Some(m.to_lowercase());
    }
    if let Some(el) = directives.get("elidir_pontuacao") {
        config.elidir_pontuacao = matches!(el.as_str(), "true" | "1" | "sim" | "yes");
    }
    if let Some(dc) = directives.get("dierese_crescente") {
        config.dierese_crescente = matches!(dc.as_str(), "true" | "1" | "sim" | "yes");
    }
    if let Some(rc) = directives
        .get("regra_contagem")
        .or_else(|| directives.get("contagem"))
    {
        config.contagem_castilho = rc.to_lowercase() != "absoluta";
    }
    if let Some(rima) = directives.get("rima") {
        config.analisar_rima = matches!(rima.as_str(), "true" | "1" | "sim" | "yes");
    }
    if let Some(s) = directives.get("saida") {
        config.modo_saida = match s.to_lowercase().as_str() {
            "typst" => ModoSaida::Typst,
            "json" => ModoSaida::Json,
            "texto" => ModoSaida::Texto,
            _ => ModoSaida::Painel,
        };
    }
    config.avisos = avisos_diretivas_parse;

    let mut versos = Vec::new();
    for linha in &verse_lines {
        let escansao = escandir_verso_com_opcoes(
            linha,
            config.elidir_pontuacao,
            config.dierese_crescente,
            config.contagem_castilho,
        );
        versos.push(escansao);
    }

    // Explicit target meter (%% metro=...): select the lowest-cost
    // alternative reaching it per verse (issue #30). Without a known
    // target the default reading stands; the stanza-dominant meter
    // never overrides it here.
    if let Some(alvo) = config
        .metro_alvo
        .as_deref()
        .and_then(crate::alternatives::interpretar_metro_alvo)
    {
        for (linha, verso) in verse_lines.iter().zip(versos.iter_mut()) {
            let candidatas = crate::alternatives::gerar_candidatas(
                linha,
                config.elidir_pontuacao,
                config.dierese_crescente,
                config.contagem_castilho,
            );
            if let Some(idx) = crate::alternatives::selecionar_por_metro_alvo(&candidatas, &alvo) {
                if idx != 0 {
                    let esc = &candidatas[idx].escansao;
                    verso.silabas = esc.silabas.clone();
                    verso.total_metricas = esc.total_metricas;
                    verso.esquema_tonico = esc.esquema_tonico.clone();
                    verso.classificacao = esc.classificacao.clone();
                }
            }
        }
    }

    let (poem_esquema_rima, esquema_rima_por_estrofe, esquema_assonante_por_estrofe) =
        if config.analisar_rima {
            aplicar_esquemas_rima(&mut versos, &verse_lines, &stanza_lines)
        } else {
            (None, Vec::new(), Vec::new())
        };

    let mut estrofes = Vec::new();
    let mut offset = 0;
    for (i, s_lines) in stanza_lines.iter().enumerate() {
        let count = s_lines.len();
        let s_versos = versos[offset..offset + count].to_vec();
        offset += count;
        estrofes.push(Estrofe {
            indice: i,
            versos: s_versos,
            linhas_originais: s_lines.clone(),
            esquema_rima: esquema_rima_por_estrofe.get(i).cloned(),
            esquema_assonante: esquema_assonante_por_estrofe.get(i).cloned(),
        });
    }

    let rimas_classificadas = if config.analisar_rima && !verse_lines.is_empty() {
        Some(crate::morphology::classificar_rimas_poema(bloco))
    } else {
        None
    };

    let poem = Poema {
        versos,
        linhas_originais: verse_lines.clone(),
        estrofes,
        esquema_rima: poem_esquema_rima,
        esquema_rima_por_estrofe,
        esquema_assonante_por_estrofe,
        rimas_classificadas,
    };

    Ok((config, poem))
}

/// Renders a poem in dual-panel HedgeDoc style.
pub fn render_painel(poema: &Poema) -> String {
    let mut out = String::new();
    for (orig, esc) in poema.linhas_originais.iter().zip(poema.versos.iter()) {
        let partes: Vec<String> = esc
            .silabas
            .iter()
            .map(|s| {
                let txt = if s.tonica {
                    format!("[{}]", s.texto)
                } else {
                    s.texto.clone()
                };
                if let Some(num) = s.numero_metrico {
                    format!("{}:{}", num, txt)
                } else {
                    format!("·{}", txt)
                }
            })
            .collect();

        let class_str = esc.classificacao.as_deref().unwrap_or("Indeterminado");
        let rima_str = if let Some(r) = &esc.rima {
            format!("[{}] ", r)
        } else {
            String::new()
        };

        out.push_str(&format!(
            "{:<40} │ {} │ {}{} [Tônicas: {:?}]\n",
            orig,
            partes.join("-"),
            rima_str,
            class_str,
            esc.esquema_tonico
        ));
    }

    if let Some(esq) = &poema.esquema_rima {
        out.push_str(&format!("\nEsquema Rímico: {}\n", esq));
    }

    out
}

/// Escapes Typst markup characters in user text (issue #31), so a
/// verse, title or author containing `#`, `*`, `_`, `@`, brackets or
/// other syntax renders literally instead of injecting markup.
pub fn escapar_typst(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    for c in texto.chars() {
        if matches!(
            c,
            '\\' | '#'
                | '$'
                | '*'
                | '_'
                | '`'
                | '@'
                | '<'
                | '>'
                | '['
                | ']'
                | '{'
                | '}'
                | '~'
                | '^'
        ) {
            saida.push('\\');
        }
        saida.push(c);
    }
    saida
}

/// Renders a poem into native Typst markup. Verse, title and author
/// text is escaped with [`escapar_typst`].
pub fn render_typst(config: &PoemaConfig, poema: &Poema) -> String {
    let mut typst = String::new();
    if let Some(titulo) = &config.titulo {
        typst.push_str(&format!("== {}\n", escapar_typst(titulo)));
    }
    if let Some(autor) = &config.autor {
        typst.push_str(&format!("_por {}_\n\n", escapar_typst(autor)));
    }

    typst.push_str("#align(center)[\n#block(width: auto)[\n");
    for (orig, esc) in poema.linhas_originais.iter().zip(poema.versos.iter()) {
        let class = esc.classificacao.as_deref().unwrap_or("");
        let rima = esc.rima.as_deref().unwrap_or("");
        typst.push_str(&format!(
            "  #grid(columns: (1fr, auto), align: (left, right), [{}], text(size: 8pt, fill: luma(120))[{} {} ({}s)])\n",
            escapar_typst(orig),
            escapar_typst(rima),
            escapar_typst(class),
            esc.total_metricas
        ));
    }
    typst.push_str("]\n]\n");
    typst
}
