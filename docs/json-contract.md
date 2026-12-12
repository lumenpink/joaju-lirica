# JSON contract

Architecture decision (Lumen, 2026-12-12, issue #28): interfaces such as
lirica are presentation only. They send text + config to the engine and
render the JSON answer; all poetic intelligence lives in joaju-lirica.

## Entry points

Rust:

```rust
use joaju_lirica::{analisar, analisar_entrada, analisar_json, AnaliseConfig, AnaliseInput};

let analise = analisar(texto, &AnaliseConfig::default())?;
let analise = analisar_entrada(&input)?;          // title/author/overrides
let json: String = analisar_json(entrada_json);   // JSON in, JSON out
```

CLI: `joaju-lirica --json < poema.txt` prints the contract answer.
`%%` directive blocks (`%% titulo=...`, `%% elidir_pontuacao=false`, …)
are honored and echoed in `config`.

`analisar_json` accepts either a full input object or a bare poem text
string. It always returns valid JSON.

## Input

```json
{
  "texto": "Amor é fogo que arde sem se ver,\nÉ ferida que dói e não se sente;",
  "titulo": "Amor é fogo que arde sem se ver",
  "autor": "Luís de Camões",
  "config": {
    "elidir_pontuacao": true,
    "dierese_crescente": false,
    "contagem_castilho": true,
    "analisar_rima": true,
    "metro_alvo": null
  },
  "overrides": [{ "verso": 1, "tonicas": [3, 6, 10] }]
}
```

Only `texto` is required. Config defaults are the canonical corpus
configuration. Blank lines separate stanzas; `%%` lines are ignored.
Inline manual markers in the text keep working (`/` forces hiatus,
`_` forces sinalefa). A structured override replaces the tonic scheme
of one verse (1-based) and reclassifies its meter; the verse is flagged
`override_aplicado: true`.

## Output

Every answer carries provenance: `schema_version`, `engine_version`,
echoed `titulo`/`autor` and the effective `config`.

```json
{
  "schema_version": "1.1",
  "engine_version": "1.0.1-dev.16+20261212.7a336fa",
  "titulo": null,
  "autor": null,
  "config": { "elidir_pontuacao": true, "dierese_crescente": false,
              "contagem_castilho": true, "analisar_rima": true,
              "metro_alvo": null },
  "versos": [{
    "indice": 1, "estrofe": 0,
    "original": "Amor é fogo que arde sem se ver,",
    "silabas": [{ "texto": "A", "span": {"inicio": 0, "fim": 1},
                  "tonica": false, "numero_metrico": 1, "fusao": false }],
    "total_metricas": 10, "total_foneticas": 10,
    "tonicas": [2, 3, 4, 6, 10],
    "metro": { "codigo": "decassilabo_heroico",
               "rotulo": "Decassílabo Heroico", "icone": "⚔️" },
    "cesuras": [5],
    "rima": { "letra": "A", "terminacao": "-er",
                "letra_estrofe": "A", "letra_assonante": "A" },
    "override_aplicado": false
  }],
  "estrofes": [{ "indice": 0, "versos": [1],
                 "esquema_rima": "A", "esquema_assonante": "A" }],
  "esquema_rima": "A",
  "esquema_rima_por_estrofe": ["A"],
  "esquema_assonante_por_estrofe": ["A"],
  "forma": { "codigo": "soneto_italiano", "nome": "Soneto Italiano (Petrarquiano)",
             "confianca_percentual": 100, "descricao": "…",
             "padrao_esperado": "…", "estrutura_detectada": "4 + 4 + 3 + 3 = 14 versos",
             "observacoes": [] },
  "rimas": {
    "avaliacao": { "esquema": "ABBA", "tipo_disposicao": "…",
                   "pureza_acustica": "…", "percentual_rimado": 100 },
    "pares": [{ "estrofe": 0, "versos": [1, 4], "tokens": ["ver", "doer"],
                "qualidade": { "codigo": "pobre", "grau": "confirmada",
                               "detalhe": null },
                "auditoria": "MesmaClasse(PosMask(2))", "eh_cliche": false,
                "motivo_cliche": null,
                "classes_morfologicas": [["Verbo"], ["Verbo"]],
                "explicacao_prosa": "Rima pobre entre palavras da mesma classe…" }]
  },
  "avisos": []
}
```

Field notes:

- `silabas[].span` are **UTF-8 byte offsets** into `versos[].original`
  (end exclusive). A fused syllable spans every word it joins.
- `numero_metrico` is null for post-tonic syllables (Castilho rule).
- `metro.codigo` and `forma.codigo` are stable machine-readable codes
  (`decassilabo_martelo`, `redondilha_maior`, `galope_beira_mar`, …);
  `rotulo`/`nome` are Portuguese display strings and may be reworded.
  Interfaces must match on codes, never on label substrings.
- `cesuras` lists metric positions after which a canonical pause falls,
  only where a word actually ends.
- `rimas.pares[].qualidade.grau` is the epistemic grade: `confirmada`,
  `provavel` or `indeterminada`. A verdict is only `confirmada` when
  the morphology evidence proves it. Quality is only evaluated for
  pairs that actually rhyme: identical words (`identica`), same-root
  pairs (`mesma_raiz`, grade `provavel` — it is a heuristic),
  assonant-only pairs (`toante`) and non-rhyming pairs (`sem_rima`)
  are explicit codes instead of pobre/rica (schema 1.1).
- Rhyme terminations are phonetically normalized from the tonic vowel
  (schema 1.1): intervocalic `s` merges with `z` (`mesa`/`beleza` ->
  `-eza`), `ss`/`ç` merge (`passo`/`braço` -> `-aso`), final `z`
  merges with `s` (`feliz`/`país` -> `-is`, `vez`/`mês` -> `-es`),
  the silent `u` of `qu`/`gu` is dropped (`quente`/`mente` ->
  `-ente`), and vowel openness is preserved (`avó` -> `-ó` does not
  rhyme with `avô` -> `-o`).
- `esquema_rima` is the overall-poem scheme, labels continuous across
  stanzas. `esquema_rima_por_estrofe` restarts labels at `A` in every
  stanza, and `esquema_assonante_por_estrofe` is the assonant (toante)
  scheme: verses sharing only the vowel sequence from the tonic
  onward share a label there. The same per-stanza schemes appear in
  `estrofes[].esquema_rima`/`esquema_assonante` (null when rhyme
  analysis is disabled; the top-level arrays are empty then).
  Per-verse labels are `versos[].rima.letra` (overall),
  `letra_estrofe` (stanza) and `letra_assonante` (assonant, stanza).
- Scheme labels never saturate at `Z`: they continue spreadsheet
  style (`AA`, `AB`, ..., `AZ`, `BA`, ...). A verse with no
  extractable termination keeps its position in scheme strings as
  `-` and has `rima: null`. Scheme strings concatenate the labels,
  so after `Z` the per-verse label is the authoritative value.
- `forma.confianca_percentual` is derived from verified criteria only
  (weighted fraction of verse count, per-verse meter, rhyme scheme and
  defining markers actually checked). There is no fixed confidence.
- `avisos` reports input the engine could not fully honor (e.g.
  `numero_ignorado` for digits, which are not scanned) instead of
  dropping it silently.

Golden fixtures live in `tests/fixtures/contract/` and are shared
contract tests: lirica should assert against the same files. Regenerate
with `UPDATE_GOLDEN=1 cargo test --test contract_tests` and review the
diff; `engine_version` is normalized in fixtures.

## Errors

Failures are structured, never silent fallbacks:

```json
{ "erro": { "codigo": "texto_vazio", "mensagem": "input contains no verse lines" } }
```

Codes: `texto_vazio` (no verse lines), `override_fora_do_intervalo`,
`entrada_invalida` (unparseable JSON input).

## Versioning and compatibility

- `schema_version` is `MAJOR.MINOR`. Adding a field, a code or a
  warning is a **minor** bump; removing a field, renaming it or
  changing its semantics is a **major** bump.
- Schema 1.1 (issue #29) is a minor bump: it adds the per-stanza and
  assonant scheme fields and the `identica`/`mesma_raiz`/`toante`/
  `sem_rima` quality codes. `esquema_rima` keeps its overall-poem
  semantics; termination values are now the phonetic normalization the
  field always claimed to carry, so some values change (`-oso` ->
  `-ozo`, `-e` -> `-é` for `Macaé`).
- Consumers must ignore unknown fields and unknown codes.
- `engine_version` is provenance only; it changes every release and
  carries no compatibility promise.
- Output field order is deterministic but consumers must not rely on it.
