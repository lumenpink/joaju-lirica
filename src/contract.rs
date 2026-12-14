//! Versioned JSON contract between the engine and its interfaces
//! (issue #28). Architecture decision (Lumen, 2026-12-12): interfaces
//! such as lirica send text + config and render the JSON answer; all
//! poetic intelligence lives here.
//!
//! Entry points:
//! - [`analisar`] / [`analisar_entrada`]: typed Rust API.
//! - [`analisar_json`]: JSON string in, JSON string out (success
//!   envelope is the analysis itself; failures are
//!   `{"erro": {"codigo": ..., "mensagem": ...}}`).
//!
//! The schema is documented in `docs/json-contract.md`. Field order is
//! deterministic (serde struct order), classifications are stable
//! codes, and every answer carries `schema_version`, `engine_version`
//! and the effective config for provenance.

use serde::{Deserialize, Serialize};

use crate::alternatives::{
    eh_ambigua, gerar_candidatas_com_limite, interpretar_metro_alvo, metro_dominante,
    selecionar_por_metro_alvo, CandidataEscansao, MAX_ALTERNATIVAS_EXPOSTAS,
};
use crate::block::Poema;
use crate::caesura::detectar_cesuras;
use crate::classifier::{classificar_ritmo_com_fronteiras, codigo_metro, icone_metro};
use crate::morphology::{
    avaliar_par_conservador, classificar_rimas_poema, refinar_token_terminal, QualidadeRima,
};
use crate::poetic_form::{avaliar_forma_poetica_expandida, codigo_forma};
use crate::rhyme::avaliar_qualidade_rimas;

/// Current JSON contract schema version. Adding a field is a minor
/// bump; removing a field or changing its semantics is a major bump.
/// 1.1 (issue #29) adds per-stanza and assonant schemes and the
/// explicit rhyme-quality codes; `esquema_rima` keeps its overall-poem
/// semantics. 1.2 (issue #30) adds per-verse alternative scansions
/// with phonological cost, the ambiguity flag and the selection
/// record; without `metro_alvo` the chosen reading is exactly the
/// pre-1.2 default, so no existing field changes semantics.
pub const SCHEMA_VERSION: &str = "1.2";

/// Analysis options (replaces positional booleans). All fields default
/// to the canonical corpus configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AnaliseConfig {
    /// Elide across punctuation instead of treating it as a caesura
    /// that blocks sinalefa (default: true).
    pub elidir_pontuacao: bool,
    /// Treat rising diphthongs as hiatuses (default: false).
    pub dierese_crescente: bool,
    /// Stop counting at the final tonic, Castilho rule (default: true).
    pub contagem_castilho: bool,
    /// Analyze end rhymes and rhyme quality (default: true).
    pub analisar_rima: bool,
    /// Optional target meter the caller expects: a meter code
    /// (`decassilabo_heroico`, `redondilha_maior`, …) or a bare
    /// syllable count (`"10"`). When known, the chosen reading of
    /// each verse is the lowest-cost candidate reaching it (issue
    /// #30); unknown values warn (`metro_alvo_desconhecido`) and fall
    /// back to the default reading.
    pub metro_alvo: Option<String>,
}

impl Default for AnaliseConfig {
    fn default() -> Self {
        Self {
            elidir_pontuacao: true,
            dierese_crescente: false,
            contagem_castilho: true,
            analisar_rima: true,
            metro_alvo: None,
        }
    }
}

/// Manual per-verse override. Inline markers in the text itself (`/`
/// forces hiatus, `_` forces sinalefa) keep working; this structured
/// form replaces the tonic scheme of one verse after scansion and
/// reclassifies its meter. `tonicas` must be non-empty and fit the
/// verse's metric positions, or the analysis fails with
/// `override_tonicas_invalidas` (issue #46).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverrideVerso {
    /// 1-based verse index.
    pub verso: usize,
    /// Replacement tonic positions (1-based metric positions).
    pub tonicas: Vec<usize>,
}

/// Contract input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnaliseInput {
    /// Poem text; blank lines separate stanzas, `%%` directive lines
    /// are ignored.
    pub texto: String,
    /// Optional title, echoed for provenance.
    #[serde(default)]
    pub titulo: Option<String>,
    /// Optional author, echoed for provenance.
    #[serde(default)]
    pub autor: Option<String>,
    /// Analysis options.
    #[serde(default)]
    pub config: AnaliseConfig,
    /// Manual per-verse overrides.
    #[serde(default)]
    pub overrides: Vec<OverrideVerso>,
}

/// Structured analysis error. `codigo` is stable across versions.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnaliseError {
    /// Input contained no verse lines.
    TextoVazio,
    /// An override referenced a verse that does not exist.
    OverrideForaDoIntervalo {
        /// Requested 1-based verse index.
        verso: usize,
        /// Number of verses in the poem.
        total_versos: usize,
    },
    /// An override's tonic list does not fit the verse (issue #46):
    /// empty, or holding a position outside `1..=max_posicao`. Such
    /// overrides used to be marked applied while no syllable became
    /// tonic, silently reclassifying the verse.
    OverrideTonicasInvalidas {
        /// 1-based verse index the override targets.
        verso: usize,
        /// Tonic positions as given.
        tonicas: Vec<usize>,
        /// Highest metric position of the verse.
        max_posicao: usize,
    },
    /// The JSON input could not be parsed as [`AnaliseInput`].
    EntradaInvalida(String),
}

impl AnaliseError {
    /// Stable machine-readable error code.
    pub fn codigo(&self) -> &'static str {
        match self {
            AnaliseError::TextoVazio => "texto_vazio",
            AnaliseError::OverrideForaDoIntervalo { .. } => "override_fora_do_intervalo",
            AnaliseError::OverrideTonicasInvalidas { .. } => "override_tonicas_invalidas",
            AnaliseError::EntradaInvalida(_) => "entrada_invalida",
        }
    }
}

impl std::fmt::Display for AnaliseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AnaliseError::TextoVazio => write!(f, "input contains no verse lines"),
            AnaliseError::OverrideForaDoIntervalo {
                verso,
                total_versos,
            } => write!(
                f,
                "override references verse {verso}, poem has {total_versos} verses"
            ),
            AnaliseError::OverrideTonicasInvalidas {
                verso,
                tonicas,
                max_posicao,
            } => {
                if tonicas.is_empty() {
                    write!(f, "override for verse {verso} has an empty tonic list")
                } else {
                    write!(
                        f,
                        "override for verse {verso} has tonic positions {tonicas:?} outside 1..={max_posicao}"
                    )
                }
            }
            AnaliseError::EntradaInvalida(msg) => write!(f, "invalid JSON input: {msg}"),
        }
    }
}

impl std::error::Error for AnaliseError {}

/// Byte span in the original verse line (UTF-8 byte offsets, end
/// exclusive). Slicing the original line with `inicio..fim` yields the
/// syllable's source text, including any fused words it spans.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Span {
    /// Start byte offset.
    pub inicio: usize,
    /// End byte offset (exclusive).
    pub fim: usize,
}

/// One poetic syllable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SilabaAnalise {
    /// Display text (`que_ar` style joins use the engine notation).
    pub texto: String,
    /// Span in the original verse line.
    pub span: Span,
    /// Whether the syllable carries tonic stress.
    pub tonica: bool,
    /// 1-based metric position, or null for post-tonic syllables.
    pub numero_metrico: Option<usize>,
    /// Whether the syllable results from cross-word elision (sinalefa).
    pub fusao: bool,
}

/// Meter classification with stable code and Portuguese label.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MetroAnalise {
    /// Stable code, e.g. `decassilabo_martelo`.
    pub codigo: String,
    /// Portuguese display label, e.g. `Decassílabo Martelo`.
    pub rotulo: String,
    /// Distinctive Unicode icon for the classification.
    pub icone: String,
}

/// Rhyme assignment of one verse.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RimaVerso {
    /// Overall-poem scheme label (`A`, `B`, ..., `Z`, `AA`, `AB`, ...).
    pub letra: String,
    /// Phonetically normalized rhyme termination (e.g. `-eza` for both
    /// `mesa` and `beleza`; `-ó` for `avó`, distinct from `-o`).
    pub terminacao: String,
    /// Scheme label within the verse's stanza, restarted at `A` in
    /// every stanza (schema 1.1).
    pub letra_estrofe: String,
    /// Assonant (toante) scheme label within the verse's stanza:
    /// verses sharing only the vowel sequence share it (schema 1.1).
    pub letra_assonante: String,
}

/// One deviation operation behind an alternative scansion (schema
/// 1.2). Codes and costs are documented in `docs/json-contract.md`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OperacaoAnalise {
    /// Stable operation code, e.g. `dialefa_cadeia`, `sinerese_fortes`.
    pub codigo: String,
    /// Portuguese explanation naming the syllables involved.
    pub descricao: String,
    /// 1-based index of the raw syllable where the operation starts.
    pub posicao: usize,
    /// Markedness cost of this operation.
    pub custo: u32,
}

/// One alternative scansion of a verse (schema 1.2). The list in
/// [`VersoAnalise::alternativas`] is ordered by cost (the default
/// reading costs 0 and is always present), capped at 8 by cost plus
/// the chosen/suggested candidate when it falls outside that window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AlternativaAnalise {
    /// Metric syllable count of this reading.
    pub total_metricas: usize,
    /// Phonetic syllable count of this reading.
    pub total_foneticas: usize,
    /// Tonic metric positions, 1-based.
    pub tonicas: Vec<usize>,
    /// Meter classification of this reading.
    pub metro: Option<MetroAnalise>,
    /// Poetic syllable texts (`que_ar` style joins use `_`).
    pub silabas: Vec<String>,
    /// Total markedness cost relative to the default reading.
    pub custo: u32,
    /// Deviation operations from the default reading.
    pub operacoes: Vec<OperacaoAnalise>,
    /// Whether this is the reading chosen for the verse.
    pub escolhida: bool,
    /// Whether this reading reaches `metro_alvo`; null without a
    /// known target meter.
    pub atinge_metro_alvo: Option<bool>,
    /// Whether this reading is the lowest-cost one reaching the
    /// stanza-dominant meter, suggested (never imposed) when there
    /// is no explicit target and the default reading differs.
    pub sugerida_por_dominante: bool,
}

/// How the chosen reading of a verse was selected (schema 1.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SelecaoAnalise {
    /// Stable reason code: `padrao` (default reading, no target),
    /// `metro_alvo` (lowest-cost reading reaching the target),
    /// `metro_alvo_nao_atingido` (no candidate reaches the target;
    /// the default reading is kept) or `metro_alvo_desconhecido`
    /// (unparseable target; the default reading is kept).
    pub motivo: String,
    /// Normalized target meter code, when one was given and known.
    pub metro_alvo: Option<String>,
    /// Required metric count of the target, when known.
    pub total_alvo: Option<usize>,
    /// Whether the chosen reading reaches the target; null without a
    /// known target.
    pub alvo_atingido: Option<bool>,
    /// Stanza-dominant metric count from the default readings, when
    /// the stanza has one (modal count, at least two verses, no tie).
    pub metro_dominante_estrofe: Option<usize>,
}

/// One analyzed verse.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VersoAnalise {
    /// 1-based verse index in the poem.
    pub indice: usize,
    /// 0-based stanza index.
    pub estrofe: usize,
    /// Original verse line, untouched.
    pub original: String,
    /// Poetic syllables with spans into `original`.
    pub silabas: Vec<SilabaAnalise>,
    /// Metric syllable count (Castilho rule when enabled).
    pub total_metricas: usize,
    /// Phonetic syllable count (all syllables, post-tonics included).
    pub total_foneticas: usize,
    /// Tonic metric positions, 1-based.
    pub tonicas: Vec<usize>,
    /// Meter classification, or null when the verse has no syllables.
    pub metro: Option<MetroAnalise>,
    /// Canonical caesura positions (metric position after which the
    /// pause falls); empty for short verses.
    pub cesuras: Vec<usize>,
    /// Rhyme assignment, when rhyme analysis is enabled.
    pub rima: Option<RimaVerso>,
    /// Whether a manual override was applied to this verse.
    pub override_aplicado: bool,
    /// Alternative scansions ordered by phonological cost, including
    /// the chosen one (schema 1.2).
    pub alternativas: Vec<AlternativaAnalise>,
    /// Whether another reading with a different count exists within
    /// one common license, or the stanza-dominant meter suggests a
    /// different reading (schema 1.2).
    pub ambiguo: bool,
    /// How the chosen reading was selected (schema 1.2).
    pub selecao: SelecaoAnalise,
}

/// One stanza.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EstrofeAnalise {
    /// 0-based stanza index.
    pub indice: usize,
    /// 1-based indices of the verses in this stanza.
    pub versos: Vec<usize>,
    /// Consonant rhyme scheme of this stanza, labels restarted at `A`;
    /// `-` marks a verse with no extractable termination. Null when
    /// rhyme analysis is disabled (schema 1.1).
    pub esquema_rima: Option<String>,
    /// Assonant (toante) rhyme scheme of this stanza; null when rhyme
    /// analysis is disabled (schema 1.1).
    pub esquema_assonante: Option<String>,
}

/// Poetic-form diagnosis.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FormaAnalise {
    /// Stable code, e.g. `soneto_italiano`, `galope_beira_mar`.
    pub codigo: String,
    /// Portuguese form name.
    pub nome: String,
    /// Adherence score 0..=100, derived from verified criteria only.
    pub confianca_percentual: u8,
    /// Portuguese description of the form.
    pub descricao: String,
    /// Canonical pattern expected.
    pub padrao_esperado: String,
    /// Detected stanza/verse layout.
    pub estrutura_detectada: String,
    /// Observations; only claims that were actually verified.
    pub observacoes: Vec<String>,
}

/// Epistemically graded rhyme quality of one pair.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct QualidadeAnalise {
    /// Stable code: `pobre`, `rica`, `preciosa`, `rara`,
    /// `provavel_pobre`, `provavel_rica`, `indeterminada`, or (schema
    /// 1.1) `identica`, `mesma_raiz`, `toante`, `sem_rima`.
    pub codigo: String,
    /// Epistemic grade: `confirmada`, `provavel` or `indeterminada`.
    pub grau: String,
    /// Justification for probable/indeterminate verdicts.
    pub detalhe: Option<String>,
}

/// One evaluated rhyme pair.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ParRimaAnalise {
    /// 0-based stanza index.
    pub estrofe: usize,
    /// 1-based verse indices of the pair.
    pub versos: (usize, usize),
    /// Rhyming terminal tokens.
    pub tokens: (String, String),
    /// Graded qualitative classification.
    pub qualidade: QualidadeAnalise,
    /// Audit trace of the underlying morphology evaluation.
    pub auditoria: String,
    /// Whether the pair is an archaic literary cliché.
    pub eh_cliche: bool,
    /// Cliché explanation, when applicable.
    pub motivo_cliche: Option<String>,
    /// Inferred morphological classes for each token (Portuguese names).
    pub classes_morfologicas: (Vec<String>, Vec<String>),
    /// Plain-prose explanation (Portuguese, end-user facing).
    pub explicacao_prosa: String,
}

/// Aggregate rhyme evaluation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AvaliacaoRimaAnalise {
    /// Rhyme scheme letters.
    pub esquema: String,
    /// Disposition type (e.g. crossed, embraced).
    pub tipo_disposicao: String,
    /// Acoustic purity label.
    pub pureza_acustica: String,
    /// Percentage of verses that rhyme.
    pub percentual_rimado: u8,
}

/// Rhyme section of the answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RimasAnalise {
    /// Aggregate evaluation, when rhyme analysis is enabled.
    pub avaliacao: Option<AvaliacaoRimaAnalise>,
    /// Evaluated pairs, refined by the conservative morphology resolver.
    pub pares: Vec<ParRimaAnalise>,
}

/// Non-fatal warning (input the engine could not fully honor).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AvisoAnalise {
    /// Stable warning code, e.g. `numero_ignorado`.
    pub codigo: String,
    /// Human-readable explanation (Portuguese).
    pub mensagem: String,
    /// 1-based verse index, when verse-specific.
    pub verso: Option<usize>,
}

/// Complete contract answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Analise {
    /// Schema version of this answer (`SCHEMA_VERSION`).
    pub schema_version: String,
    /// Engine version that produced the answer.
    pub engine_version: String,
    /// Title echoed from the input.
    pub titulo: Option<String>,
    /// Author echoed from the input.
    pub autor: Option<String>,
    /// Effective configuration used.
    pub config: AnaliseConfig,
    /// Analyzed verses in order.
    pub versos: Vec<VersoAnalise>,
    /// Stanza layout.
    pub estrofes: Vec<EstrofeAnalise>,
    /// Overall rhyme scheme labels across the whole poem, continuous
    /// across stanzas, when rhyme analysis is enabled. `-` marks a
    /// verse with no extractable termination; after `Z` labels grow
    /// (`AA`, `AB`, ...), so per-verse `rima.letra` is authoritative.
    pub esquema_rima: Option<String>,
    /// Consonant rhyme scheme per stanza, labels restarted at `A` in
    /// each stanza (schema 1.1). Empty when rhyme analysis is disabled.
    pub esquema_rima_por_estrofe: Vec<String>,
    /// Assonant (toante) rhyme scheme per stanza (schema 1.1). Empty
    /// when rhyme analysis is disabled.
    pub esquema_assonante_por_estrofe: Vec<String>,
    /// Poetic-form diagnosis, when a form is recognized.
    pub forma: Option<FormaAnalise>,
    /// Rhyme pairs and aggregate evaluation.
    pub rimas: RimasAnalise,
    /// Non-fatal warnings.
    pub avisos: Vec<AvisoAnalise>,
}

fn metro_analise(rotulo: &str) -> MetroAnalise {
    MetroAnalise {
        codigo: codigo_metro(rotulo).to_string(),
        rotulo: rotulo.to_string(),
        icone: icone_metro(rotulo).to_string(),
    }
}

fn alternativa_analise(
    candidata: &CandidataEscansao,
    escolhida: bool,
    atinge_metro_alvo: Option<bool>,
    sugerida_por_dominante: bool,
) -> AlternativaAnalise {
    AlternativaAnalise {
        total_metricas: candidata.escansao.total_metricas,
        total_foneticas: candidata.escansao.silabas.len(),
        tonicas: candidata.escansao.esquema_tonico.clone(),
        metro: candidata
            .escansao
            .classificacao
            .as_deref()
            .map(metro_analise),
        silabas: candidata
            .escansao
            .silabas
            .iter()
            .map(|s| s.texto.clone())
            .collect(),
        custo: candidata.custo,
        operacoes: candidata
            .operacoes
            .iter()
            .map(|op| OperacaoAnalise {
                codigo: op.codigo.clone(),
                descricao: op.descricao.clone(),
                posicao: op.posicao,
                custo: op.custo,
            })
            .collect(),
        escolhida,
        atinge_metro_alvo,
        sugerida_por_dominante,
    }
}

fn qualidade_analise(q: &QualidadeRima, detalhe: Option<String>) -> QualidadeAnalise {
    let (codigo, grau) = match q {
        QualidadeRima::Pobre => ("pobre", "confirmada"),
        QualidadeRima::Rica => ("rica", "confirmada"),
        QualidadeRima::Preciosa => ("preciosa", "confirmada"),
        QualidadeRima::Rara => ("rara", "confirmada"),
        QualidadeRima::ProvavelPobre { .. } => ("provavel_pobre", "provavel"),
        QualidadeRima::ProvavelRica { .. } => ("provavel_rica", "provavel"),
        QualidadeRima::Indeterminada { .. } => ("indeterminada", "indeterminada"),
        QualidadeRima::Identica => ("identica", "confirmada"),
        // Same-root detection is a heuristic: probable, never confirmed.
        QualidadeRima::MesmaRaiz => ("mesma_raiz", "provavel"),
        QualidadeRima::Toante => ("toante", "confirmada"),
        QualidadeRima::SemRima => ("sem_rima", "confirmada"),
    };
    QualidadeAnalise {
        codigo: codigo.to_string(),
        grau: grau.to_string(),
        detalhe,
    }
}

/// Analyzes a poem text with the given options.
pub fn analisar(texto: &str, config: &AnaliseConfig) -> Result<Analise, AnaliseError> {
    analisar_entrada(&AnaliseInput {
        texto: texto.to_string(),
        titulo: None,
        autor: None,
        config: config.clone(),
        overrides: Vec::new(),
    })
}

/// Analyzes a full contract input.
pub fn analisar_entrada(input: &AnaliseInput) -> Result<Analise, AnaliseError> {
    let cfg = &input.config;
    let mut poema: Poema = crate::escandir_poema(
        &input.texto,
        cfg.elidir_pontuacao,
        cfg.dierese_crescente,
        cfg.contagem_castilho,
        cfg.analisar_rima,
    );
    if poema.versos.is_empty() {
        return Err(AnaliseError::TextoVazio);
    }
    for ov in &input.overrides {
        if ov.verso == 0 || ov.verso > poema.versos.len() {
            return Err(AnaliseError::OverrideForaDoIntervalo {
                verso: ov.verso,
                total_versos: poema.versos.len(),
            });
        }
        // Issue #46: the verse index was validated but the tonic
        // values were not. An empty list or a position the verse does
        // not have is an error, in the same spirit as the index
        // check, instead of an "applied" override that tonifies
        // nothing and silently reclassifies the verse.
        let max_posicao = poema.versos[ov.verso - 1]
            .silabas
            .iter()
            .filter_map(|s| s.numero_metrico)
            .max()
            .unwrap_or(0);
        if ov.tonicas.is_empty() || ov.tonicas.iter().any(|&t| t == 0 || t > max_posicao) {
            return Err(AnaliseError::OverrideTonicasInvalidas {
                verso: ov.verso,
                tonicas: ov.tonicas.clone(),
                max_posicao,
            });
        }
    }

    let mut avisos = Vec::new();
    // Issue #46: `%%` directive lines in the input text are ignored
    // as configuration here, but a malformed, unknown, duplicated or
    // invalid-valued one is not silent.
    for mensagem in crate::block::avisos_diretivas(&input.texto) {
        avisos.push(AvisoAnalise {
            codigo: "diretiva_invalida".to_string(),
            mensagem,
            verso: None,
        });
    }
    for (i, linha) in poema.linhas_originais.iter().enumerate() {
        if linha.chars().any(|c| c.is_ascii_digit()) {
            avisos.push(AvisoAnalise {
                codigo: "numero_ignorado".to_string(),
                mensagem: "Numerais não são escandidos e foram ignorados neste verso.".to_string(),
                verso: Some(i + 1),
            });
        }
        // Issue #46: the engine has no phonology for non-Latin
        // scripts; warn instead of returning an invented scansion
        // with a straight face.
        if crate::normalize::contem_texto_fora_do_dominio(linha) {
            avisos.push(AvisoAnalise {
                codigo: "texto_fora_do_dominio".to_string(),
                mensagem: "Verso contém texto em sistema de escrita não latino, que o motor não sabe escandir; a escansão deste verso é aproximada e pode estar incorreta.".to_string(),
                verso: Some(i + 1),
            });
        }
    }

    // Alternative scansions and target-meter selection (issue #30,
    // schema 1.2). Without a known `metro_alvo` the chosen reading
    // is the default (candidate 0, cost 0) exactly as before 1.2;
    // the stanza-dominant meter only marks a suggestion. With a
    // known target, the lowest-cost candidate reaching it becomes
    // the verse reading; when none reaches it, the default is kept
    // and the selection record says so.
    let alvo_bruto = cfg.metro_alvo.as_deref();
    let alvo = alvo_bruto.and_then(interpretar_metro_alvo);
    if let (Some(bruto), None) = (alvo_bruto, &alvo) {
        avisos.push(AvisoAnalise {
            codigo: "metro_alvo_desconhecido".to_string(),
            mensagem: format!("Metro alvo '{bruto}' não reconhecido; leitura padrão mantida."),
            verso: None,
        });
    }
    let mut dominante_do_verso: Vec<Option<usize>> = vec![None; poema.versos.len()];
    {
        let mut offset = 0usize;
        for estrofe in &poema.estrofes {
            let totais: Vec<usize> = estrofe.versos.iter().map(|v| v.total_metricas).collect();
            let dominante = metro_dominante(&totais);
            for k in 0..estrofe.versos.len() {
                dominante_do_verso[offset + k] = dominante;
            }
            offset += estrofe.versos.len();
        }
    }
    struct InfoSelecao {
        alternativas: Vec<AlternativaAnalise>,
        ambiguo: bool,
        selecao: SelecaoAnalise,
    }
    let mut infos_selecao: Vec<InfoSelecao> = Vec::with_capacity(poema.versos.len());
    // Enumerate the per-verse dominant meter (exactly one entry per
    // verse) instead of a range loop: clippy 1.99 in the CI image
    // rejects the range form (`needless_range_loop`), and the
    // restructure is behavior-identical.
    for (i, dominante_estrofe) in dominante_do_verso.iter().enumerate() {
        let dominante_estrofe = *dominante_estrofe;
        let geradas = gerar_candidatas_com_limite(
            &poema.linhas_originais[i],
            cfg.elidir_pontuacao,
            cfg.dierese_crescente,
            cfg.contagem_castilho,
        );
        if geradas.limitada {
            avisos.push(AvisoAnalise {
                codigo: "alternativas_limitadas".to_string(),
                mensagem: "Verso com decisões demais: as escansões alternativas foram geradas com limite e a lista pode estar parcial (issue #45).".to_string(),
                verso: Some(i + 1),
            });
        }
        let candidatas = geradas.candidatas;
        if candidatas.is_empty() {
            infos_selecao.push(InfoSelecao {
                alternativas: Vec::new(),
                ambiguo: false,
                selecao: SelecaoAnalise {
                    motivo: "padrao".to_string(),
                    metro_alvo: alvo.as_ref().map(|a| a.codigo.clone()),
                    total_alvo: alvo.as_ref().map(|a| a.total),
                    alvo_atingido: None,
                    metro_dominante_estrofe: dominante_estrofe,
                },
            });
            continue;
        }
        let (escolhida, motivo, alvo_atingido) = match (&alvo, alvo_bruto) {
            (Some(alvo), _) => match selecionar_por_metro_alvo(&candidatas, alvo) {
                Some(idx) => (idx, "metro_alvo", Some(true)),
                None => (0, "metro_alvo_nao_atingido", Some(false)),
            },
            (None, Some(_)) => (0, "metro_alvo_desconhecido", None),
            (None, None) => (0, "padrao", None),
        };
        // Stanza-dominant suggestion: exposed and flagged, never
        // imposed over the default reading.
        let sugerida = if alvo.is_none() {
            dominante_estrofe.and_then(|dominante| {
                if candidatas[0].escansao.total_metricas != dominante {
                    candidatas
                        .iter()
                        .position(|c| c.escansao.total_metricas == dominante)
                } else {
                    None
                }
            })
        } else {
            None
        };
        let ambiguo = eh_ambigua(&candidatas, escolhida) || sugerida.is_some();
        let mut expostos: Vec<usize> =
            (0..candidatas.len().min(MAX_ALTERNATIVAS_EXPOSTAS)).collect();
        if !expostos.contains(&escolhida) {
            expostos.push(escolhida);
        }
        if let Some(sug) = sugerida {
            if !expostos.contains(&sug) {
                expostos.push(sug);
            }
        }
        // Keep the exposed list in candidate (cost) order even when
        // the chosen/suggested candidate came from past the cap.
        expostos.sort_unstable();
        let alternativas = expostos
            .iter()
            .map(|&idx| {
                alternativa_analise(
                    &candidatas[idx],
                    idx == escolhida,
                    alvo.as_ref()
                        .map(|a| crate::alternatives::atinge_metro_alvo(&candidatas[idx], a)),
                    Some(idx) == sugerida,
                )
            })
            .collect();
        if escolhida != 0 {
            let esc = &candidatas[escolhida].escansao;
            let verso = &mut poema.versos[i];
            verso.silabas = esc.silabas.clone();
            verso.total_metricas = esc.total_metricas;
            verso.esquema_tonico = esc.esquema_tonico.clone();
            verso.classificacao = esc.classificacao.clone();
        }
        infos_selecao.push(InfoSelecao {
            alternativas,
            ambiguo,
            selecao: SelecaoAnalise {
                motivo: motivo.to_string(),
                metro_alvo: alvo.as_ref().map(|a| a.codigo.clone()),
                total_alvo: alvo.as_ref().map(|a| a.total),
                alvo_atingido,
                metro_dominante_estrofe: dominante_estrofe,
            },
        });
    }
    // Keep the stanza copies in sync with any target-selected reading
    // before form diagnosis reads them.
    {
        let mut offset = 0usize;
        for estrofe in poema.estrofes.iter_mut() {
            let n = estrofe.versos.len();
            estrofe.versos = poema.versos[offset..offset + n].to_vec();
            offset += n;
        }
    }

    // Apply manual tonic overrides before classification/caesura.
    let mut override_aplicado = vec![false; poema.versos.len()];
    for ov in &input.overrides {
        let esc = &mut poema.versos[ov.verso - 1];
        esc.esquema_tonico = ov.tonicas.clone();
        for sil in esc.silabas.iter_mut() {
            sil.tonica = sil.numero_metrico.is_some_and(|n| ov.tonicas.contains(&n));
        }
        let fronteiras: Vec<usize> = esc
            .silabas
            .iter()
            .filter_map(|s| s.numero_metrico)
            .collect();
        esc.classificacao =
            classificar_ritmo_com_fronteiras(esc.total_metricas, &esc.esquema_tonico, &fronteiras);
        override_aplicado[ov.verso - 1] = true;
    }

    // Stanza index per verse.
    let mut estrofe_do_verso = vec![0usize; poema.versos.len()];
    let mut estrofes = Vec::new();
    let mut offset = 0usize;
    for (i, estrofe) in poema.estrofes.iter().enumerate() {
        let indices: Vec<usize> = (offset + 1..=offset + estrofe.versos.len()).collect();
        for idx in &indices {
            estrofe_do_verso[idx - 1] = i;
        }
        offset += estrofe.versos.len();
        estrofes.push(EstrofeAnalise {
            indice: i,
            versos: indices,
            esquema_rima: estrofe.esquema_rima.clone(),
            esquema_assonante: estrofe.esquema_assonante.clone(),
        });
    }

    let versos: Vec<VersoAnalise> = poema
        .versos
        .iter()
        .enumerate()
        .map(|(i, esc)| {
            let original = poema.linhas_originais[i].clone();
            let metro = esc.classificacao.as_deref().map(metro_analise);
            let cesuras = detectar_cesuras(
                &original,
                &esc.silabas,
                esc.total_metricas,
                &esc.esquema_tonico,
                metro.as_ref().map(|m| m.codigo.as_str()),
            );
            VersoAnalise {
                indice: i + 1,
                estrofe: estrofe_do_verso[i],
                original,
                silabas: esc
                    .silabas
                    .iter()
                    .map(|s| SilabaAnalise {
                        texto: s.texto.clone(),
                        span: Span {
                            inicio: s.span.start,
                            fim: s.span.end,
                        },
                        tonica: s.tonica,
                        numero_metrico: s.numero_metrico,
                        fusao: s.fusao,
                    })
                    .collect(),
                total_metricas: esc.total_metricas,
                total_foneticas: esc.silabas.len(),
                tonicas: esc.esquema_tonico.clone(),
                metro,
                cesuras,
                rima: match (
                    &esc.rima,
                    &esc.rima_terminacao,
                    &esc.rima_letra_estrofe,
                    &esc.rima_letra_assonante,
                ) {
                    (Some(letra), Some(terminacao), Some(letra_estrofe), Some(letra_assonante)) => {
                        Some(RimaVerso {
                            letra: letra.clone(),
                            terminacao: terminacao.clone(),
                            letra_estrofe: letra_estrofe.clone(),
                            letra_assonante: letra_assonante.clone(),
                        })
                    }
                    _ => None,
                },
                override_aplicado: override_aplicado[i],
                alternativas: infos_selecao[i].alternativas.clone(),
                ambiguo: infos_selecao[i].ambiguo,
                selecao: infos_selecao[i].selecao.clone(),
            }
        })
        .collect();

    let forma = avaliar_forma_poetica_expandida(&poema).map(|d| FormaAnalise {
        codigo: codigo_forma(&d.nome).to_string(),
        nome: d.nome,
        confianca_percentual: d.confianca_percentual,
        descricao: d.descricao,
        padrao_esperado: d.padrao_esperado,
        estrutura_detectada: d.estrutura_detectada,
        observacoes: d.observacoes,
    });

    let rimas = if cfg.analisar_rima {
        let avaliacao = poema.esquema_rima.as_ref().map(|_| {
            let info = avaliar_qualidade_rimas(&poema);
            AvaliacaoRimaAnalise {
                esquema: info.esquema,
                tipo_disposicao: info.tipo_disposicao,
                pureza_acustica: info.pureza_acustica,
                percentual_rimado: info.percentual_rimado,
            }
        });
        let texto_limpo: String = input
            .texto
            .lines()
            .filter(|l| !l.trim().starts_with("%%"))
            .collect::<Vec<_>>()
            .join("\n");
        let relatorio = classificar_rimas_poema(&texto_limpo);
        let mut pares = Vec::new();
        for (i, estrofe) in relatorio.estrofes.into_iter().enumerate() {
            for par in estrofe.pares_avaliados {
                let linha = |v: usize| {
                    poema
                        .linhas_originais
                        .get(v.saturating_sub(1))
                        .map(String::as_str)
                        .unwrap_or("")
                };
                let mut tok1 = refinar_token_terminal(linha(par.versos.0));
                if tok1.texto.is_empty() {
                    tok1.texto = par.tokens.0.clone();
                    tok1.base = par.tokens.0.clone();
                }
                let mut tok2 = refinar_token_terminal(linha(par.versos.1));
                if tok2.texto.is_empty() {
                    tok2.texto = par.tokens.1.clone();
                    tok2.base = par.tokens.1.clone();
                }
                let detalhe_original = match &par.classificacao {
                    QualidadeRima::ProvavelPobre { justificativa }
                    | QualidadeRima::ProvavelRica { justificativa } => Some(justificativa.clone()),
                    QualidadeRima::Indeterminada { motivo } => Some(format!("{motivo:?}")),
                    QualidadeRima::MesmaRaiz => Some(
                        "Mesma raiz por prefixação derivacional (heurística conservadora)"
                            .to_string(),
                    ),
                    _ => None,
                };
                let res = avaliar_par_conservador(
                    &tok1,
                    &tok2,
                    &par.classificacao,
                    detalhe_original.as_deref(),
                );
                pares.push(ParRimaAnalise {
                    estrofe: i,
                    versos: par.versos,
                    tokens: par.tokens,
                    qualidade: qualidade_analise(&res.qualidade, res.detalhe),
                    auditoria: format!("{:?}", par.auditoria),
                    eh_cliche: par.eh_cliche,
                    motivo_cliche: par.motivo_cliche,
                    classes_morfologicas: res.classes,
                    explicacao_prosa: res.prosa,
                });
            }
        }
        RimasAnalise { avaliacao, pares }
    } else {
        RimasAnalise {
            avaliacao: None,
            pares: Vec::new(),
        }
    };

    Ok(Analise {
        schema_version: SCHEMA_VERSION.to_string(),
        engine_version: crate::VERSION.to_string(),
        titulo: input.titulo.clone(),
        autor: input.autor.clone(),
        config: cfg.clone(),
        versos,
        estrofes,
        esquema_rima: poema.esquema_rima.clone(),
        esquema_rima_por_estrofe: poema.esquema_rima_por_estrofe.clone(),
        esquema_assonante_por_estrofe: poema.esquema_assonante_por_estrofe.clone(),
        forma,
        rimas,
        avisos,
    })
}

/// JSON-in/JSON-out contract endpoint. Accepts either a full
/// [`AnaliseInput`] object or a bare poem text string. Always returns
/// valid JSON: the analysis on success, or
/// `{"erro": {"codigo": ..., "mensagem": ...}}` on failure.
pub fn analisar_json(entrada: &str) -> String {
    let resultado = if entrada.trim_start().starts_with('{') {
        serde_json::from_str::<AnaliseInput>(entrada)
            .map_err(|e| AnaliseError::EntradaInvalida(e.to_string()))
            .and_then(|input| analisar_entrada(&input))
    } else {
        analisar(entrada, &AnaliseConfig::default())
    };
    match resultado {
        Ok(analise) => serde_json::to_string_pretty(&analise)
            .unwrap_or_else(|e| erro_json("serializacao", &e.to_string())),
        Err(e) => erro_json(e.codigo(), &e.to_string()),
    }
}

fn erro_json(codigo: &str, mensagem: &str) -> String {
    serde_json::json!({
        "erro": { "codigo": codigo, "mensagem": mensagem }
    })
    .to_string()
}
