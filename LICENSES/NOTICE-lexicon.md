# Lexicon dataset notice

The morphological lexicon shipped with this project —
`src/morphology/data/lexicon_pt.fst`, compiled from the committed dataset
source `scripts/lexicon_entries.tsv` — is a derived linguistic resource
that mixes sources under different licenses:

- **DELAS / Unitex-PB (NILC/USP)** — lemma and category data from the
  DELAS dictionary of the Unitex-PB project, obtained through the
  `datasets-br/unitex-pt-br` mirror at pinned commit
  `e361443535058ca0c031ded21817078220913243`. Unitex language resources
  are distributed under the **Lesser General Public License for
  Linguistic Resources (LGPLLR)**; the full text is in
  [`LGPLLR.txt`](LGPLLR.txt) in this directory. The DELAS-derived portion
  of the dataset, and the dataset as a work based on it, are distributed
  under the LGPLLR terms, with attribution to the Unitex-PB project
  (NILC, ICMC/USP).
- **MorphoBr** — full-form entries from MorphoBr (Alencar, Cuconato &
  Rademaker, 2018, *Texto Livre* 11(3), DOI
  10.17851/1983-3652.11.3.1-25), release `v2026.11`
  (`morphobr.tsv.gz`, SHA-256
  `0a7fc8a15d59e0046a4a232725902f9a344224b33d4154134ad71e1ff264748c`),
  distributed under Apache-2.0.
- **This project** — the hand-curated canonical table, closed classes,
  corpus vocabulary selection and generation pipeline are Apache-2.0,
  like the code.

The code of this crate is Apache-2.0 (see `../LICENSE`). That does not
relicense the dataset: whoever redistributes the lexicon blob or the TSV
must keep this notice and the LGPLLR text with it.

Provenance and the reproducible regeneration path are documented in
[`../docs/lexicon-provenance.md`](../docs/lexicon-provenance.md).
