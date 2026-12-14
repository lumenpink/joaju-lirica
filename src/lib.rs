//! # joaju-lirica
//!
//! A fast, deterministic Rust library for Portuguese poetic scansion, rhythm analysis,
//! metric classification, and rhyme schemes.

#![warn(missing_docs)]

pub mod alternatives;
pub mod block;
pub mod caesura;
pub mod classifier;
pub mod morphology;
pub mod normalize;
pub mod phonotactics;
pub mod poetic_form;
pub mod rhyme;
pub mod scansion;
pub mod syllabary;
pub mod tonic;

pub use alternatives::{
    atinge_metro_alvo, eh_ambigua, gerar_candidatas, gerar_candidatas_com_limite,
    interpretar_metro_alvo, metro_dominante, selecionar_por_metro_alvo, CandidataEscansao,
    CandidatasGeradas, MetroAlvo, OperacaoEscansao, JANELA_DECISOES_LOCAIS,
    LIMIAR_CUSTO_AMBIGUIDADE, LIMITE_DECISOES_ENUMERACAO_TOTAL, MAX_ALTERNATIVAS_EXPOSTAS,
    MAX_CANDIDATAS_DISTINTAS, MAX_OPERACOES_POR_CANDIDATA,
};
pub use block::{
    avisos_diretivas, escapar_typst, parse_lirica_block, render_painel, render_typst, Estrofe,
    LiricaError, ModoSaida, Poema, PoemaConfig,
};
pub use classifier::{classificar_ritmo, classificar_ritmo_com_fronteiras, icone_metro};
pub use morphology::{
    avaliar_par_conservador, avaliar_par_rima, classificar_rimas_poema, extrair_token_rimante,
    refinar_token_terminal, EstrofeRimas, IndeterminadoMotivo, JustificativaAuditoria,
    ParRimaAvaliado, PosMask, QualidadeRima, RelatorioRimasPoema, ResultadoAvaliacaoConservadora,
    TokenRefinado, TokenRimante,
};
pub use normalize::{contem_texto_fora_do_dominio, normalizar_entrada};
pub use poetic_form::{
    avaliar_forma_poetica, avaliar_forma_poetica_expandida, codigo_forma, DiagnosticoForma,
};
pub use rhyme::{
    analisar_esquema_rimas, analisar_esquemas_por_estrofe, aplicar_esquemas_rima,
    avaliar_qualidade_rimas, chave_assonante, extrair_terminacao_assonante,
    extrair_terminacao_rima, mesma_palavra, mesma_raiz_provavel, relacao_rima, rotulo_esquema,
    EsquemaEstrofe, InfoAvaliacaoRima, InfoRima, RelacaoRima, MARCADOR_SEM_TERMINACAO,
};
pub use scansion::{escandir_verso, escandir_verso_com_opcoes, EscansaoVerso, SilabaPoetica};
pub use syllabary::separar_silabas_com_spans;
pub use tonic::descobrir_tonica;

/// Scans a multi-line poem text block with full options, automatically executing scansion,
/// stanza grouping, and rhyme detection across all verses.
pub fn escandir_poema(
    texto: &str,
    elidir_pontuacao: bool,
    dierese_crescente: bool,
    contagem_castilho: bool,
    analisar_rima: bool,
) -> Poema {
    let mut linhas = Vec::new();
    let mut versos = Vec::new();
    let mut stanza_lines: Vec<Vec<String>> = Vec::new();
    let mut current_stanza: Vec<String> = Vec::new();

    for linha_bruta in texto.lines() {
        // Issue #31: normalize before processing; the stored original
        // line is the normalized one, so syllable spans slice it.
        let linha_norm = normalizar_entrada(linha_bruta);
        let linha = linha_norm.as_str();
        let trimmed = linha.trim();
        if trimmed.starts_with("%%") {
            continue;
        } else if trimmed.is_empty() {
            if !current_stanza.is_empty() {
                stanza_lines.push(current_stanza);
                current_stanza = Vec::new();
            }
        } else {
            let esc = escandir_verso_com_opcoes(
                linha,
                elidir_pontuacao,
                dierese_crescente,
                contagem_castilho,
            );
            versos.push(esc);
            linhas.push(linha.to_string());
            current_stanza.push(linha.to_string());
        }
    }
    if !current_stanza.is_empty() {
        stanza_lines.push(current_stanza);
    }

    let (esquema_rima, esquema_rima_por_estrofe, esquema_assonante_por_estrofe) =
        if analisar_rima && !linhas.is_empty() {
            aplicar_esquemas_rima(&mut versos, &linhas, &stanza_lines)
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

    let rimas_classificadas = if analisar_rima && !linhas.is_empty() {
        Some(crate::morphology::classificar_rimas_poema(texto))
    } else {
        None
    };

    Poema {
        versos,
        linhas_originais: linhas,
        estrofes,
        esquema_rima,
        esquema_rima_por_estrofe,
        esquema_assonante_por_estrofe,
        rimas_classificadas,
    }
}

/// Module version identifier.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Versioned JSON contract (issue #28); see `docs/json-contract.md`.
#[cfg(feature = "serde")]
pub mod contract;
#[cfg(feature = "serde")]
pub use contract::{
    analisar, analisar_entrada, analisar_json, AlternativaAnalise, Analise, AnaliseConfig,
    AnaliseError, AnaliseInput, OperacaoAnalise, OverrideVerso, SelecaoAnalise, SCHEMA_VERSION,
};
