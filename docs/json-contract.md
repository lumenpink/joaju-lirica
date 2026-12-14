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

CLI input detection (issue #46): input whose first non-whitespace
character is `{` is a JSON contract input and goes to `analisar_json`
before any other heuristic — pretty-printed JSON and compact JSON
whose text contains a `%%` line included. Anything else is a lirica
block (multi-line or carrying `%%` directives) or a single verse.
Invalid UTF-8 on stdin is a clean error (`utf8_invalido`, exit 1),
never a panic.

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
`override_aplicado: true`. The override's `tonicas` must be non-empty
and every position must exist in the verse (`1..=` its highest metric
position); an empty list or an out-of-range position fails with
`override_tonicas_invalidas` (issue #46), in the same spirit as the
verse-index check (`override_fora_do_intervalo`).

`config.metro_alvo` is the target meter (schema 1.2): a meter code
(`decassilabo`, `decassilabo_heroico`, `redondilha_maior`,
`alexandrino_classico`, …), a bare syllable count (`"10"`), or an
accented/spaced spelling (`"Decassílabo Heroico"`). See
"Alternative scansions" below. An unknown value does not fail the
analysis: it warns (`metro_alvo_desconhecido`) and the default
reading is kept. A signed value is not a count: `"-5"` is unknown,
not `5` (issue #46).

## Output

Every answer carries provenance: `schema_version`, `engine_version`,
echoed `titulo`/`autor` and the effective `config`.

```json
{
  "schema_version": "1.2",
  "engine_version": "1.0.1-dev.17+20261212.95dcf37",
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
    "override_aplicado": false,
    "alternativas": [{
      "total_metricas": 10, "total_foneticas": 10, "tonicas": [2, 3, 4, 6, 10],
      "metro": { "codigo": "decassilabo_heroico", "rotulo": "…", "icone": "⚔️" },
      "silabas": ["A", "mor", "é", "fo", "go", "que_ar", "de", "sem", "se", "ver"],
      "custo": 0, "operacoes": [], "escolhida": true,
      "atinge_metro_alvo": null, "sugerida_por_dominante": false }],
    "ambiguo": true,
    "selecao": { "motivo": "padrao", "metro_alvo": null, "total_alvo": null,
                 "alvo_atingido": null, "metro_dominante_estrofe": 10 }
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
- Input is normalized before processing (issue #31): NFD-decomposed
  accents compose to NFC and typographic apostrophes (`’`, `‘`, `ʼ`)
  fold to `'`. `versos[].original` is the normalized line, and spans
  slice it. Numerals are never scanned and never silent: they warn
  `numero_ignorado` here and on stderr in the CLI human renderers.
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
  `numero_ignorado` for digits, which are not scanned, and
  `metro_alvo_desconhecido` for an unparseable target meter, schema
  1.2) instead of dropping it silently. It also reports
  `alternativas_limitadas` for a verse whose alternative generation
  hit the bounded-generation limits of issue #45, in which case that
  verse's `alternativas` list may be partial; the chosen reading is
  unaffected. Issue #46 adds two more: `diretiva_invalida` for a `%%`
  directive line in the input text that is malformed, unknown,
  duplicated or carries an invalid value (directives are otherwise
  ignored on this path), and `texto_fora_do_dominio` for a verse
  containing letters from a non-Latin writing system, whose scansion
  the engine cannot actually perform and is only approximate.
- `alternativas`, `ambiguo` and `selecao` (schema 1.2) are documented
  under "Alternative scansions" below.

## Alternative scansions (schema 1.2)

Every verse carries `alternativas`: candidate readings generated by
sinalefa/dialefa variants (three-vowel chains, fusion after a tonic
vowel, hiatus before a tonic lexical syllable) and syneresis/dieresis
of rising diphthongs, each with `total_metricas`, `tonicas`, `metro`,
`silabas`, total `custo` and the `operacoes` that distinguish it from
the default reading. Costs are markedness costs relative to the
unmarked default, which always costs 0; every operation costs at
least 1, so the default reading can never be inverted by the cost
table. Manual markers (`/`, `_`) and configured punctuation blocks
are never toggled, and a fused group never exceeds three vowel
nuclei. Candidates combine at most 3 operations; the exposed list is
ordered by cost (ties: fewer operations, then operation
position/code, then count, then syllable text) and capped at 8 by
cost, plus the chosen/suggested candidate when it falls outside that
window, so long verses cannot explode the output.

| operation code | reading | cost |
|---|---|---|
| `dialefa_cadeia` | break the second link of a default three-vowel chain (`corre‿o \| infinito`) | 1 |
| `dialefa_apos_tonica` | hiatus after a tonic vowel where the default fuses an unaccented tonic monosyllable into a clitic | 1 |
| `dialefa_antes_tonica` | hiatus before a tonic syllable where the default fuses (`sempre \| ontem`) | 2 |
| `sinalefa_cadeia` | fuse the third link of a chain the default keeps in dialefa (`que‿a‿alma`) | 2 |
| `sinerese_crescente` | syneresis of semivowel + strong vowel (`vi-o` → `vio`) | 2 (+1 if either nucleus is tonic) |
| `dierese_crescente` | dieresis of a rising diphthong (`rio` → `ri-o`) | 2 (+1 if the syllable is tonic) |
| `dialefa_atona` | hiatus between two atonic syllables where the default fuses (`que \| a`) | 3 |
| `sinalefa_apos_tonica_clitico` | fusion after a tonic vowel into an atonic clitic/article (`É‿um`) | 3 |
| `sinalefa_antes_tonica_lexical` | fusion before a tonic accented `í`/`ú` (`gente‿ímpia`) | 3 |
| `sinerese_fortes` | syneresis of two strong vowels (`po-e-ta` → `poe-ta`) | 3 (+1 if either nucleus is tonic) |
| `sinerese_decrescente` | syneresis forming a falling diphthong (`a-in-da` → `ain-da`) | 3 (+1 if either nucleus is tonic) |
| `sinalefa_apos_tonica` | fusion after a tonic vowel into a lexical word (`lá‿estava`) | 4 (5 before a tonic syllable) |
| `sinalefa_apos_ditongo` | fusion after a falling/nasal diphthong (`não‿era`) | 5 |
| `sinerese_hiato_acentuado` | syneresis into a tonic accented `í`/`ú` (`sa-í-da`) | 5 |

Selection, recorded per verse in `selecao.motivo`:

- `padrao` — no target meter: the chosen reading (`escolhida: true`)
  is the cost-0 default, exactly the pre-1.2 reading. The
  stanza-dominant meter (modal count of the default readings, at
  least two verses, no tie; `selecao.metro_dominante_estrofe`) never
  overrides it: when the default differs from the dominant, the
  lowest-cost candidate reaching the dominant is flagged
  `sugerida_por_dominante: true` instead.
- `metro_alvo` — a known `config.metro_alvo`: the chosen reading is
  the lowest-cost candidate reaching the target. Generic targets
  match on count; named patterns also require their tonic scheme
  (`decassilabo_heroico` accepts any 6-10 reading,
  `decassilabo_safico` requires 4-8-10, martelo/redondilhas/
  Alexandrine require the exact classification). Each alternative
  reports `atinge_metro_alvo`.
- `metro_alvo_nao_atingido` — no candidate reaches the target: the
  default reading is kept and `selecao.alvo_atingido` is false,
  rather than forcing the closest strained reading.
- `metro_alvo_desconhecido` — unparseable target (see `avisos`):
  the default reading is kept.

`ambiguo: true` means another reading with a different metric count
exists within one common license (cost ≤ 4), or the stanza-dominant
meter suggests a different reading: the chosen reading is not the
sole fact the text supports, and `selecao` says how it was resolved.
A manual tonic override, when present, is applied after selection
and still wins for `tonicas`/`metro`.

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
`override_tonicas_invalidas` (an override's tonic list is empty or
holds a position the verse does not have; issue #46),
`entrada_invalida` (unparseable JSON input).

## Versioning and compatibility

- `schema_version` is `MAJOR.MINOR`. Adding a field, a code or a
  warning is a **minor** bump; removing a field, renaming it or
  changing its semantics is a **major** bump.
- Schema 1.2 (issue #30) is a minor bump: it adds per-verse
  `alternativas`/`ambiguo`/`selecao` and the
  `metro_alvo_desconhecido` warning. Without `metro_alvo` the chosen
  reading is identical to the pre-1.2 default for every verse
  (asserted over the whole canonical corpus), so no existing field
  changes semantics; with `metro_alvo` the caller explicitly asks
  for target-based selection, which is what the field always
  promised.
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
