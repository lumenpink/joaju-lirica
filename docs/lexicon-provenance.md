# Lexicon provenance (`src/morphology/data/lexicon_pt.fst`)

Audit recorded for issue #31 (2026-12-12). This document states what
could be recovered from the repository itself; where the record is
incomplete, it says so instead of inventing provenance.

## What the blob is

`lexicon_pt.fst` (~910 KB) is a finite-state map from lowercase
Portuguese word forms to a part-of-speech bitmask (`PosMask`), embedded
with `include_bytes!` in `src/morphology/dafsa.rs` and consulted by the
rhyme-quality morphology evaluation. It is a derived dataset, not
hand-written code.

## How it was produced (as recorded in the repo)

Two in-repo artifacts describe the pipeline:

1. `scripts/generate_lexicon_dataset.py` merges, in order:
   - the hand-curated canonical table `TABELA_CANONICA` in
     `src/morphology/dafsa.rs` (this project's own data);
   - `DELAS.csv` lemmas downloaded at generation time from the
     `datasets-br/unitex-pt-br` mirror
     (`https://raw.githubusercontent.com/datasets-br/unitex-pt-br/master/data/mirror/DELAS.csv`),
     i.e. the Unitex-PB DELAS dictionary (NILC/USP), whose language
     resources are distributed by Unitex/GramLab under the LGPLLR
     (Lesser General Public License for Linguistic Resources);
   - the vocabulary of the canonical corpus
     (`tests/corpus/gabarito_canonico.json`; see
     `docs/corpus-licensing.md` for that corpus's own licensing);
   - MorphoBr full forms read from a local `/tmp/morphobr/` checkout
     (adverbs, adjectives, nouns, verbs), filtered to lemmas present
     in DELAS or the corpus. MorphoBr (Alencar, Cuconato & Rademaker,
     2018, *Texto Livre* 11(3), DOI 10.17851/1983-3652.11.3.1-25) is an
     open-source lexicon reported as Apache-2.0, itself derived from
     the Unitex-PB and LABEL-LEX (via FreeLing) dictionaries;
   - a curated explicit table in the script itself (closed classes,
     corpus proper names, archaisms, elided forms — this project's
     own data).
   Output: `scripts/lexicon_entries.tsv` (word, mask), sorted.
2. `src/bin/build_lexicon.rs` compiles that TSV into the FST blob:
   `cargo run --bin build-lexicon -- scripts/lexicon_entries.tsv src/morphology/data/lexicon_pt.fst`.

## What is NOT recorded (honest gaps)

- The exact snapshots used for the committed blob are not pinned: no
  DELAS revision, no MorphoBr version/commit, and the `/tmp/morphobr/`
  checkout was never in this repo. Regeneration today would fetch
  whatever the mirror currently serves and requires obtaining MorphoBr
  separately, so the committed blob is **not bit-reproducible from
  this repository alone**. The pipeline above is the regeneration
  path; exact reproduction needs the original snapshots.
- `scripts/lexicon_entries.tsv` is not committed, so the blob cannot
  be audited entry-by-entry from the repo without regenerating it.
- License hygiene is therefore mixed and needs the maintainer's
  decision: the project's own tables are Apache-2.0 like the crate,
  MorphoBr is reported Apache-2.0, but the DELAS/Unitex-PB portion
  carries LGPLLR terms, which this Apache-2.0 crate does not currently
  reproduce. This audit records the fact; it does not resolve it.
  Options include shipping the LGPLLR notice with the dataset,
  regenerating from Apache-2.0-only sources, or replacing the blob
  with the curated table alone at some coverage cost.

## Regeneration checklist (when snapshots are pinned)

1. Pin DELAS and MorphoBr revisions and record them here.
2. Place MorphoBr at `/tmp/morphobr/` (or update the script path).
3. Run `python3 scripts/generate_lexicon_dataset.py` (build-time only;
   Python is not a runtime dependency).
4. Run the `build-lexicon` binary as above.
5. Commit the TSV alongside the blob so the dataset is auditable, and
   run the full test suite — rhyme classification depends on it.
