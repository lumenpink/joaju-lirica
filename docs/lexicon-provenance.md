# Lexicon provenance (`src/morphology/data/lexicon_pt.fst`)

Audit recorded for issue #31 (2026-12-12); maintainer decision recorded
in issue #42 (2026-12-13): keep the DELAS/Unitex-PB portion and ship the
LGPLLR notice with the dataset, rather than regenerating from
Apache-2.0-only sources or dropping to the curated table alone.

> **License notice.** The lexicon dataset contains data derived from the
> DELAS dictionary of the Unitex-PB project (NILC/USP), distributed under
> the Lesser General Public License for Linguistic Resources (LGPLLR).
> The full license text is in
> [`LICENSES/LGPLLR.txt`](../LICENSES/LGPLLR.txt) and the attribution
> notice in [`LICENSES/NOTICE-lexicon.md`](../LICENSES/NOTICE-lexicon.md).
> The dataset source is committed at `scripts/lexicon_entries.tsv`.
> Redistributing the blob or the TSV requires keeping the notice and
> license text with it. The code of this crate is Apache-2.0; that does
> not relicense the dataset.

## What the blob is

`lexicon_pt.fst` (~900 KB, 1,135,723 entries) is a finite-state map from
lowercase Portuguese word forms to a part-of-speech bitmask (`PosMask`),
embedded with `include_bytes!` in `src/morphology/dafsa.rs` and consulted
by the rhyme-quality morphology evaluation. It is a derived dataset, not
hand-written code, and it is rebuilt from the committed TSV:

```bash
cargo run --bin build-lexicon -- scripts/lexicon_entries.tsv src/morphology/data/lexicon_pt.fst
```

## Sources (pinned)

`scripts/generate_lexicon_dataset.py` (build-time only; Python is not a
runtime dependency) merges, in order:

1. The hand-curated canonical table `TABELA_CANONICA` in
   `src/morphology/dafsa.rs` (this project's own data, Apache-2.0).
2. `DELAS.csv` lemmas from the Unitex-PB DELAS dictionary (NILC/USP),
   via the `datasets-br/unitex-pt-br` mirror pinned at commit
   `e361443535058ca0c031ded21817078220913243`
   (`data/mirror/DELAS.csv` at that revision; 67,943 lemmas). Unitex
   language resources are distributed under the LGPLLR — see the notice
   above.
3. The vocabulary of the canonical corpus
   (`tests/corpus/gabarito_canonico.json`; see
   `docs/corpus-licensing.md` for that corpus's own licensing), used as
   a selection filter.
4. MorphoBr full forms (Alencar, Cuconato & Rademaker, 2018, *Texto
   Livre* 11(3), DOI 10.17851/1983-3652.11.3.1-25; Apache-2.0), release
   `v2026.11`, asset `morphobr.tsv.gz` with SHA-256
   `0a7fc8a15d59e0046a4a232725902f9a344224b33d4154134ad71e1ff264748c`,
   filtered to lemmas present in DELAS or the corpus. MorphoBr is itself
   historically derived from the Unitex-PB and LABEL-LEX (via FreeLing)
   dictionaries, which is one more reason the LGPLLR notice travels with
   the dataset.
5. A curated explicit table in the script itself (closed classes, corpus
   proper names, archaisms, elided forms — this project's own data,
   Apache-2.0).

Output: `scripts/lexicon_entries.tsv` (word, mask), sorted, committed
alongside the blob so the dataset is auditable entry by entry.

## Regeneration (reproducible path)

```bash
python3 scripts/generate_lexicon_dataset.py
cargo run --bin build-lexicon -- scripts/lexicon_entries.tsv src/morphology/data/lexicon_pt.fst
cargo test   # rhyme classification depends on the lexicon
```

The script downloads the pinned DELAS revision and the pinned MorphoBr
release asset into `scripts/.sources/` (gitignored), verifies the
MorphoBr SHA-256, and fails loudly on any source error — a partial
lexicon is never generated silently. To move to newer sources, update
the pinned constants at the top of the script and this document in the
same change, and report the entry diff (added / removed / mask-changed)
in the PR.

## History and measured impact of the #42 regeneration

The blob shipped before #42 (909,845 bytes, 1,132,638 entries) had been
generated from unpinned snapshots — DELAS from the mirror's moving
`master` and MorphoBr full forms from a local checkout that was never in
this repo — with no TSV committed. Regenerating from the pinned sources
above produced 1,135,723 entries (blob 902,529 bytes): **+3,556 added,
−471 removed, 59 part-of-speech masks changed** (for example `anda`
verb → verb+noun, `bate` verb+noun → verb; removed forms are mostly
obsolete diminutives and archaic verb forms such as `adjouvera`).

Measured impact: the full test suite, the canonical corpus ratchet and
the contract golden fixtures are unchanged — no rhyme classification in
the corpus or fixtures moved. The regenerated blob and its TSV are what
ship from #42 on.

An intermediate attempt is worth recording so nobody repeats it:
regenerating from a current MorphoBr *repository checkout* instead of
the release asset yields only 167,829 entries, because the repo's
`verbs/*.dict` files no longer carry full verb forms (those live in the
release `morphobr.tsv.gz`). That blob loses forms such as `existia`,
`satisfazia` and `pelejou`, degrading rhyme pairs to `indeterminada`.
The release asset is the correct source.
