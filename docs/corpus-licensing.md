# Canonical corpus licensing audit

Audit date: 2026-12-12 (issue #26). Rule applied: under Brazilian law
(Lei 9.610/98), patrimonial rights last for the author's life plus 70
years, counted from 1 January of the year after death. In 2026, works by
authors who died in 1955 or earlier are in the public domain. Educational
use is not a blanket exception (art. 46 covers citation of passages for
study and small excerpts), so this public corpus only keeps
public-domain texts, the author-dedicated fixture below, and the flagged
fixtures at the end.

The corpus was not reduced by this audit: it went from 61 poems, 573
verses and 106 declarative mutations to **62 poems, 607 verses and 111
mutations**. Every removed poem was replaced by a public-domain text of
equivalent form or meter coverage (see the replacement table).

## Removed in this audit (rights-restricted, no license)

| Poem id | Author | Died | Protected until |
| --- | --- | --- | --- |
| `vinicius_fidelidade`, `vinicius_separacao` | Vinícius de Moraes | 1980 | end of 2050 |
| `patativa_assare_triste_partida` | Patativa do Assaré | 2002 | end of 2072 |
| `cecilia_meireles_motivo` | Cecília Meireles | 1964 | end of 2034 |
| `drummond_meio_caminho` | Carlos Drummond de Andrade | 1987 | end of 2057 |
| `cordel_pavao_misterioso` | José Camelo de Melo Rezende | 1964 | end of 2034 |
| `pajada_gaucha_pampa` | Jayme Caetano Braun | 1999 | end of 2069 |

Notes:

- Authorship of *O Romance do Pavão Misterioso* is disputed between José
  Camelo de Melo Rezende (1885–1964) and João Melchíades Ferreira da
  Silva (1869–1933). It was removed anyway: at least one claimant's
  rights run until the end of 2034.
- Inline test verses quoting Vinícius were also replaced with
  public-domain verses.

## Removed by author decision

`profana_shakespeariano`, a Shakespearean sonnet by the project author,
was removed from the corpus and from every test that referenced it on
2026-12-12, by the author's own decision: she does not want its adult
theme in the public corpus and does not want to license it at this time.
It is not public domain and must not be re-added without a new decision
from her.

## Public-domain replacements

Each text below was checked line by line against the cited source on
2026-12-12. Spelling was modernized where the source uses pre-reform
orthography (for example `cavalleiros` → `cavalheiros`, `ansia` →
`ânsia`, `Cabellos` → `Cabelos`); modernized spelling does not create new
rights over the underlying public-domain text. Expected verse counts were
audited by hand against the meter; where the engine disagrees, the
deviation is recorded in `tests/corpus/known_deviations.json`.

| Poem id | Replaces | Author (died) | Coverage | Source checked |
| --- | --- | --- | --- | --- |
| `camoes_eu_cantarei` | `vinicius_fidelidade` | Luís de Camões (1580) | Decasyllabic sonnet, 4 mutations | Public-domain sonnet; same form, meter and mutation pattern as the removed poem |
| `bocage_ja_bocage` | `vinicius_separacao` | Manuel Maria Barbosa du Bocage (1805) | Decasyllabic sonnet, 4 mutations | Public-domain sonnet; same form, meter and mutation pattern as the removed poem |
| `leandro_cavalo_defecava_dinheiro` | `patativa_assare_triste_partida`, `cordel_pavao_misterioso` | Leandro Gomes de Barros (1918) | Cordel sextilha in redondilha maior (7), 2 mutations | Wikisource transcription of the folheto: https://pt.wikisource.org/wiki/O_cavalo_que_defecava_dinheiro (first sextilha) |
| `leandro_batalha_oliveiros_decima` | `pajada_gaucha_pampa` | Leandro Gomes de Barros (1918) | Décima (ABBAACCDDC) in redondilha maior (7), 2 mutations | Wikisource transcription of the folheto: https://pt.wikisource.org/wiki/A_Batalha_de_Oliveiros_com_Ferrabraz (first décima) |
| `sa_carneiro_dispersao` | `cecilia_meireles_motivo` | Mário de Sá-Carneiro (1916) | Quatrains in redondilha maior (7) | Project Gutenberg, *Dispersão — 12 poesias*, author's edition, Lisbon, 1914: https://www.gutenberg.org/cache/epub/21799/pg21799-images.html (first three quatrains of "Dispersão") |
| `campos_tabacaria_abertura` | `drummond_meio_caminho` | Álvaro de Campos / Fernando Pessoa (1935) | Free verse, short and long lines | Wikisource: https://pt.wikisource.org/wiki/Tabacaria (opening stanza; first published in *Presença* no. 39, Coimbra, July 1933) |
| `florbela_eu` | `profana_shakespeariano` | Florbela Espanca (1930) | Decasyllabic sonnet, 4 mutations | Project Gutenberg, *Livro de Mágoas* (1919), modernized-spelling version: https://www.gutenberg.org/cache/epub/17610/modern/livro.txt ("Eu...") |
| `francisca_julia_angelus` | `profana_shakespeariano` (additional sonnet coverage) | Francisca Júlia (1920) | Alexandrine sonnet (12), 4 mutations | Wikisource: https://pt.wikisource.org/wiki/%C3%82ngelus_(Francisca_J%C3%BAlia) |
| `camoes_descalca_vai_para_a_fonte` | Popular redondilha coverage (vilancete) | Luís de Camões (1580) | Vilancete: mote plus two voltas in redondilha maior (7) | Wikisource, *Obras completas de Luis de Camões III* (1843), pp. 102–103: https://pt.wikisource.org/wiki/P%C3%A1gina:Obras_completas_de_Luis_de_Cam%C3%B5es_III_(1843).djvu/101 and https://pt.wikisource.org/wiki/P%C3%A1gina:Obras_completas_de_Luis_de_Cam%C3%B5es_III_(1843).djvu/102 |

## Author-dedicated to the public domain

| Poem id | Author | Status |
| --- | --- | --- |
| `sentinelas_fonotaticos_fronteira` | Lumen Pink (project author, living) | Synthetic phonotactic sentinel verses **dedicated to the public domain by the author** on 2026-12-12. Anyone may copy, modify and redistribute them for any purpose, without attribution. |

## Kept with unverified provenance (needs confirmation)

These entries are attributed to a tradition or to an unnamed adapter.
Exact-phrase web searches on 2026-12-12 found no published source, which
suggests project-written fixtures in traditional forms, but that is not
proof. They are **not** claimed to be public domain or traditional until
their provenance is confirmed by the maintainer; if any turns out to be a
third-party text or translation, it must be licensed or removed.

| Poem id | Attribution in corpus | Concern |
| --- | --- | --- |
| `spenseriano_nome_areia` | Edmund Spenser (died 1599), Lusophone adaptation | Original is public domain; the adapter/translator is unknown, and a translation carries its own rights |
| `sonetilha_lirica` | "Tradição Lírica" | No source found |
| `septilha_cordel_linhas` | "Tradição Popular Nordestina" | No source found |
| `ze_limeira_martelo` | "Tradição do Repente / Cordel" | No source found; not attributed to Zé Limeira (died 1954) in the corpus |
| `galope_beira_mar_calunga` | "Tradição do Repente Nordestino" | No source found |

## Everything else

All remaining named authors died in 1955 or earlier (the most recent are
Fernando Pessoa, died 1935, and Florbela Espanca, died 1930), so their
texts are in the public domain in Brazil. Modernized spelling in some
transcriptions does not create new rights over the underlying text.
