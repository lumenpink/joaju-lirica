# joaju-lirica

Deterministic poetic scansion and rhythm analysis engine in Rust for
Portuguese verse.

## Canonical corpus (ground truth)

Validation runs verse by verse against the canonical corpus
(`tests/corpus/gabarito_canonico.json`): **67 poems, 681 verses and 125
declarative mutations**, from medieval Galician-Portuguese lyric to
modernism and popular forms (cordel, repente, sonnet variants).

The corpus test is a ratchet, not an approximation metric:

- Every verse must match its audited metric count (Castilho counting, up to
  the final tonic syllable), except the deviations recorded in
  `tests/corpus/known_deviations.json`.
- The comparison is exact set equality: a new deviation fails CI, and fixing
  a known deviation without removing its allowlist entry also fails. The
  allowlist may only shrink.
- The expected poetic form is asserted by name, with known form mismatches
  recorded in the same allowlist.
- Current state: 48/67 poems scan at 100% and 645/681 verses are exact; the
  remaining 36 deviations are the allowlist, classified by the #34 audit as
  engine limitations or poetic-license readings decided by the meter.
  Corpus errors found by that audit were removed, not allowlisted. The #34
  expansion added three-vowel elision chains to the engine (17 deviations
  fixed) and five corpus entries aimed at isolated phenomena: triple
  chains with clitic bridge, hiatus/sinalefa minimal pairs, syneresis and
  dieresis of rising diphthongs, lexical hiatus (`ainda`, `rainha`,
  `bainha`) and popular forms (cordel sextilha, martelo agalopado
  sentinels). Coverage by phenomenon is documented in
  [docs/corpus-licensing.md](docs/corpus-licensing.md).

The former `golden_50.json` corpus was removed: it duplicated a 51-poem
subset of the canonical corpus with weaker assertions, so it validated
nothing the ratchet does not.

Corpus licensing (which poems are public domain, which were removed and
why, and which fixtures still need provenance confirmation) is recorded in
[docs/corpus-licensing.md](docs/corpus-licensing.md). This corpus is the
source of truth; the copy kept in the `lirica` repository at
`site/gabarito.json` (there is no `site/` directory in this repository)
must be re-synced whenever it changes.

## Default configuration

The API defaults match the configuration validated by the corpus:
`elidir_pontuacao = true` (punctuation does not block sinalefa),
`dierese_crescente = false`, and Castilho counting on. This applies to
`escandir_verso`, `PoemaConfig::default()` and therefore the CLI. Pass
explicit options (`escandir_verso_com_opcoes`, `%%` directives) to opt out.

## JSON contract

Interfaces send text + config and render the JSON answer; all poetic
intelligence lives in the engine. `analisar(texto, &AnaliseConfig)`,
`analisar_entrada(&AnaliseInput)` and `analisar_json(json)` return a
versioned answer (`schema_version`, `engine_version`, echoed config,
verses with syllable spans, stable meter/form codes, caesuras, graded
rhyme pairs, warnings). The CLI exposes it as `joaju-lirica --json`.
See [docs/json-contract.md](docs/json-contract.md).

## Features

- Phonological treatment of clitics: indivisible atonic contractions (`ao`,
  `aos`, `pro`, `pros`, `pra`, `pras`) and fusion of contiguous clitic
  chains (`Transforma-se o amador` becomes `se_o_a`).
- Three-vowel elision chains: up to three vowel nuclei fuse, heterogeneous
  timbres included, when the chain starts unstressed and the middle link
  is an atonic clitic, article or conjunction, or the tonic copula `é`
  (`poeta‿é‿um`, `afaga‿é‿a`, `venho‿a‿estranhar`), even ending in a
  tonic lexical syllable (`serra‿a‿águia`). Function-word heads keep the
  classical dialefa (`como | o acidente`); a tonic on the 5th syllable
  vetoes the Martelo label, so heroic 1-3-5-6-10 verses stay heroic.
- Canonical post-tonic syneresis: vowel clusters after a graphic accent
  (`etéreo`, `mágoa`, `glória`, `níveo`) treated as rising diphthongs.
- Poetic form diagnosis: Petrarchan and Shakespearean sonnets, Camonian
  octaves, décima espinela, haiku, redondilhas and Brazilian popular
  forms (galope à beira-mar, pajada gaúcha, folheto de cordel), with
  confidence derived from verified criteria only.
- Rich and poor rhyme classification with epistemic grades and audit
  trails, plus strict rhyme schemes (ABBA, CDCD, and so on).

## GOST compliance

This project follows the [GOST](https://gambi.2lp.in/lumen/gost) standard
with the transfeminist [Lilya](https://lilya.2lp.in) 2.2.0 profile (free,
autonomous and transfeminist software, maintained by
[lumen.pink](https://lumen.pink)).

- GOST version: `3.0`
- Declared languages: `rust,shell`
- License: `Apache-2.0` (code); lexicon dataset includes LGPLLR data, see below

## Getting started

```bash
git clone https://codeberg.org/lumenpink/joaju-lirica.git
cd joaju-lirica

# Run the full test suite, including the canonical corpus ratchet
cargo test

# Strict Gosplan conformance check
cccp check --strict
```

## Lexicon data license (LGPLLR)

The morphological lexicon embedded in the engine
(`src/morphology/data/lexicon_pt.fst`, word form → part-of-speech, used by
rhyme-quality classification) is a derived dataset. It contains data
derived from the **DELAS dictionary of the Unitex-PB project (NILC/USP)**,
distributed under the **Lesser General Public License for Linguistic
Resources (LGPLLR)**, mixed with MorphoBr full forms (Apache-2.0) and this
project's own curated tables (Apache-2.0).

The dataset source is committed at `scripts/lexicon_entries.tsv` and the
blob is rebuilt from it; source revisions are pinned in
`scripts/generate_lexicon_dataset.py`. The full LGPLLR text and the
attribution notice live in [LICENSES/](LICENSES/NOTICE-lexicon.md), and
provenance plus the reproducible regeneration path are documented in
[docs/lexicon-provenance.md](docs/lexicon-provenance.md). Redistributing
the lexicon blob or TSV requires keeping that notice and license text
with it. The code itself remains Apache-2.0.

## License

Code distributed under the [Apache-2.0](./LICENSE) license. The lexicon
dataset carries LGPLLR terms for its DELAS/Unitex-PB-derived portion; see
the section above and [LICENSES/NOTICE-lexicon.md](LICENSES/NOTICE-lexicon.md).
Corpus poems keep their own status; see
[docs/corpus-licensing.md](docs/corpus-licensing.md).
