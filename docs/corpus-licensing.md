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
verses and 106 declarative mutations to 62 poems, 607 verses and 111
mutations. Every removed poem was replaced by a public-domain text of
equivalent form or meter coverage (see the replacement table). The #34
sanitization below then took it to **62 poems, 628 verses and 125
mutations**, replacing invented or paraphrased texts with canonical ones.
The expansion phase of #34 then took it to **67 poems, 681 verses and 125
mutations** (see the expansion section below).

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
| `campos_tabacaria_abertura` | `drummond_meio_caminho` | Álvaro de Campos / Fernando Pessoa (1935) | Free verse, short and long lines | Wikisource: https://pt.wikisource.org/wiki/Tabacaria (opening stanza). **Removed again in #34**: free-verse expected counts encode an arbitrary performative reading, so it does not belong in the ratchet; replaced by `bilac_musica_brasileira` |
| `florbela_eu` | `profana_shakespeariano` | Florbela Espanca (1930) | Decasyllabic sonnet, 4 mutations | Project Gutenberg, *Livro de Mágoas* (1919), modernized-spelling version: https://www.gutenberg.org/cache/epub/17610/modern/livro.txt ("Eu...") |
| `francisca_julia_angelus` | `profana_shakespeariano` (additional sonnet coverage) | Francisca Júlia (1920) | Alexandrine sonnet (12), 4 mutations | Wikisource: https://pt.wikisource.org/wiki/%C3%82ngelus_(Francisca_J%C3%BAlia) |
| `camoes_descalca_vai_para_a_fonte` | Popular redondilha coverage (vilancete) | Luís de Camões (1580) | Vilancete: mote plus two voltas in redondilha maior (7) | Wikisource, *Obras completas de Luis de Camões III* (1843), pp. 102–103: https://pt.wikisource.org/wiki/P%C3%A1gina:Obras_completas_de_Luis_de_Cam%C3%B5es_III_(1843).djvu/101 and https://pt.wikisource.org/wiki/P%C3%A1gina:Obras_completas_de_Luis_de_Cam%C3%B5es_III_(1843).djvu/102 |


## Sanitization audit (#34, 2026-12-12)

The #34 audit scanned all 67 known deviations by hand and classified them
as 15 engine bugs, 36 corpus errors (27 of them invented or paraphrased
text under a real author) and 17 poetic-license readings. This section
records the corpus-side fixes. Engine limitations (three-vowel elision
chains, syneresis, hiatus before a tonic lexical syllable) were **not**
fixed here; they remain in `tests/corpus/known_deviations.json`, which
went from 67 verse deviations and 3 form mismatches to **54 verse
deviations and no form mismatches**. Poems scanning at 100% went from
31/62 to 36/62.

### Canonical texts restored

Each text below was checked line by line against the cited source on
2026-12-12. Spelling is modernized where the source uses pre-reform
orthography; editorial variants that affect scansion are noted.

| Poem id | What was wrong | Source checked |
| --- | --- | --- |
| `gregorio_matos_instabilidade` | Last verse missing its initial "A"; tercets paraphrased | *Seleção de Obras Poéticas*, Biblioteca Virtual do Estudante Brasileiro/USP, poem 317: http://livros01.livrosgratis.com.br/bv000119.pdf |
| `gregorio_matos_maria` | Verses 6-8 and 10 paraphrased | Same *Seleção*, poem 319; verse 10 uses the modern-edition reading "trota" (not "trata") |
| `gregorio_matos_cristo` | Tercets paraphrased | Academia Brasileira de Letras, textos escolhidos: https://www.academia.org.br/node/112/textos-escolhidos |
| `prosopopeia_canto1` | Whole octave invented | Wikisource: https://pt.wikisource.org/wiki/Prosopop%C3%A9ia |
| `claudio_manuel_soneto7` | Tercets invented | *Poemas* (Cultrix, 1966), Biblioteca Virtual do Estudante Brasileiro/USP: https://curso-objetivo.br/vestibular/assets/download/obras-literarias/claudio-manuel-da-costa/poemas.pdf |
| `bocage_olha_marilia` | Verses 3-14 paraphrased | *Obras Completas de Bocage* I/I (Imprensa Nacional, ed. Daniel Pires), sonnet 58: https://imprensanacional.pt/wp-content/uploads/2022/09/AF_Miolo_Bocage_I_Tomo_I.pdf |
| `bocage_inverno` | Paraphrased; canonical sonnet is "Convite a Marília" | Same edition, sonnet 42 |
| `basilio_gama_uraguai` | Verses 2-4 invented | Wikisource: https://pt.wikisource.org/wiki/O_Uraguai/I |
| `alvares_azevedo_lembranca_morrer` | Verses 2-4 invented; stanza is 10/10/10/6, not four decasyllables | *Lira dos Vinte Anos*, Biblioteca Virtual do Estudante Brasileiro/USP: https://curso-objetivo.br/vestibular/assets/download/obras-literarias/alvares-de-azevedo/lira-dos-vinte-anos.pdf |
| `raimundo_correia_as_pombas` | Verses 4-14 paraphrased | *Poesias completas* (org. Múcio Leão, 1948) transcription: https://www.escritas.org/PT/raimundo-correia |
| `raimundo_correia_mal_secreto` | Verses 2-14 paraphrased | Wikisource, Machado de Assis preface to *Sinfonias* (1883): https://pt.wikisource.org/wiki/Raimundo_Correia:_Sinfonias |
| `alberto_oliveira_vaso_chines` | Whole sonnet paraphrased | Wikisource, *Poesias* djvu p. 125: https://pt.wikisource.org/wiki/P%C3%A1gina:Poesias_(Alberto_de_Oliveira).djvu/125 |
| `alberto_oliveira_vaso_grego` | Whole sonnet paraphrased | *Poesias completas* (critical edition, UERJ, 1978) transcription: https://www.escritas.org/pt/alberto-de-oliveira (verse 5 "que a suspendia"; the "que o" variant is recorded in the audit) |
| `cruz_sousa_sinfonias` | Invented quatrain; authentic text is a 14-verse sonnet | *Broquéis* (1893): https://www.understory.com.br/obras/broqueis |
| `cruz_sousa_bracos` | Whole sonnet paraphrased | *Broquéis* (1893), same source |
| `cruz_sousa_sideracoes` | First quatrain only, with "cristal gelado" for "cristais gelados", under a wrong id (`cruz_sousa_carceres`); full sonnet restored and id renamed | *Broquéis* (1893), same source |
| `camilo_pessanha_caminho` | Only verse 1 authentic | *Clepsidra*, BibVirt/USP: https://ia801504.us.archive.org/22/items/clepsidra_580/clepsidra.pdf (poem enters the editions organized by João de Castro Osório, not the 1920 *Clepsydra*) |
| `augusto_anjos_vencido` | Verses 1-2 and 6 corrupted/invented | *Eu* (1912), Wikisource: https://pt.wikisource.org/wiki/Versos_%C3%ADntimos |

### Removed and replaced

| Removed | Why | Replacement |
| --- | --- | --- |
| `campos_tabacaria_abertura` | Free verse: expected counts encode an arbitrary, internally inconsistent performative reading; not ratchet material | `bilac_musica_brasileira`, Olavo Bilac (died 1918), decasyllabic sonnet, text checked at https://www.elsonfroes.com.br/sonetario/bilac.htm |
| `ze_limeira_martelo` | Hypermetric fixture with no source; authentic Zé Limeira (died 1954) martelo text could not be located with confidence, and the attribution of the circulating verses is disputed (Orlando Tejo's book is reported to contain verses by contemporaries), so public-domain status cannot be claimed | `leandro_doze_pares_decima`, Leandro Gomes de Barros (died 1918), heptasyllabic décima ABBAACCDDC from *A Batalha de Oliveiros com Ferrabrás*, checked at https://acervo.ifce.edu.br/acesso-rapido/concursos-publicos/editais/pesquisa/oche-olimpiada-de-ciencias-humanas-do-estado-do-ceara/2021/palestra-sobre-literatura-de-cordel/@@download/file/PALESTRA%20SOBRE%20LITERATURA%20DE%20CORDEL.pdf |

Authentic martelo agalopado coverage is therefore **absent** until a
primary folheto with a securely public-domain martelo is located; the
corpus does not fake it with an unattributed fixture. The #34 expansion
added clearly labeled author-dedicated sentinel martelo verses instead
(see below), which cover the form without claiming authenticity.

### Expected form and meter corrections

- `pessoa_autopsicografia`: three redondilha-maior quatrains (ABAB CDCD
  EFEF), neither "Quadra / Trova Popular" as a single stanza nor a
  sonetilha. The form detector has no name for this, so
  `forma_esperada` is null instead of wrong.
- `galope_beira_mar_calunga`: eneasyllabic synthetic décima, not a
  hendecasyllabic galope à beira-mar. Verse 8 honestly counts 8, so the
  expected counts are no longer uniform and `metro_esperado` is null.
  No authentic public-domain galope with secure authorship was located
  (the genre is attributed to José Pretinho, without dates or surviving
  text in the sources checked); the fixture stays flagged, not claimed.
- `camilo_pessanha_caminho`: authentic text is an Italian sonnet; the
  former English-sonnet diagnosis was correct for the invented text.
- `camoes_descalca_vai_para_a_fonte`: vilancete (mote plus two voltas);
  the detector has no vilancete name, so `forma_esperada` stays null and
  the form is recorded in the title.
- `alvares_azevedo_lembranca_morrer`: expected counts 10/10/10/6 and
  `metro_esperado` null, replacing the wrong uniform decasyllable claim.

### Fixture provenance attempts (#34)

Exact-title and exact-phrase searches were run for
`spenseriano_nome_areia`, `sonetilha_lirica`, `septilha_cordel_linhas`
and `galope_beira_mar_calunga`. None was located as a published work
with that title; the Spenser item matches *Amoretti* LXXV in structure
but no published Lusophone adaptation with that title was found. All
four are now labeled in the corpus as synthetic fixtures of unknown
provenance. They are **not** claimed to be public domain or traditional;
if any turns out to be a third-party text or translation, it must be
licensed or removed.

## Expansion audit (#34, 2026-12-12)

The expansion phase implemented three-vowel elision chains in the engine
and grew the corpus by isolated phenomenon, from 62 poems / 628 verses to
**67 poems / 681 verses** (125 mutations unchanged). Poems scanning at
100% went from 38/62 to 48/67 and exact verses from 578/628 to 645/681;
the allowlist went from 50 to 36 deviations (18 fixed by the chain rule
and the `ainda` lexical hiatus; 4 license entries added with explicit
justification in `tests/corpus/known_deviations.json`: two dialefa
readings against the default triple fusion, one `ainda` syneresis in
Camões, and one dialefa in the newly added Florbela sonnet).

### Canonical texts added

| Poem id | Author (died) | Coverage | Source checked |
| --- | --- | --- | --- |
| `leandro_cavalo_terceira_sextilha` | Leandro Gomes de Barros (1918) | Cordel sextilha in redondilha maior; dieresis in `servia` (ser-vi-a) | Wikisource transcription of the folheto, third sextilha: https://pt.wikisource.org/wiki/O_cavalo_que_defecava_dinheiro |
| `florbela_vaidade` | Florbela Espanca (1930) | Decasyllabic sonnet; two triple chains (`verso‿a‿imensidade`, `profunda‿e‿insatisfeita`), dieresis in `poetisa` | Project Gutenberg, *Livro de Mágoas* (1919), modernized-spelling version: https://www.gutenberg.org/cache/epub/17610/modern/livro.txt ("Vaidade"). Verse 13 is a dialefa license recorded in the allowlist |

### Sentinel verses added

New phonotactic sentinels, dedicated to the public domain by the author
on 2026-12-12 like the existing matrix (see the table below). Expected
counts were argued by hand per phenomenon, not copied from engine
output:

| Poem id | Verses | Phenomena isolated |
| --- | ---: | --- |
| `sentinelas_elisao_ternaria` | 11 | Triple chains: copula bridge (`casa‿é‿a`, `rio‿é‿um`), article bridge ending tonic (`praia‿a‿onda`), preposition head (`para‿o‿amor`), conjunction bridge (`cintila‿e‿ao`), clitic-pronoun head (`Se‿a‿alma`), enclitic bridge (`toca-a‿e`); minimal pairs: function-head dialefa (`como \| o rio`), `a ela` hiatus vs `a alma` triple fusion, `É \| um` hiatus after a tonic vowel |
| `sentinelas_hiato_sinerese` | 12 | Lexical hiatus (`ainda`, `rainha`, `bainha`, `caindo`); post-tonic syneresis of rising diphthongs (`história`, `glória`, `mágoa`, `etéreo`, `série`); dieresis (`poesia`, `dia`, `rio`, `viola`) |
| `sentinelas_martelo_agalopado` | 10 | Martelo agalopado décima (ABBAACCDDC), every verse 3-6-10 with no tonic on the 5th syllable; popular-form coverage without claiming an authentic folheto text |


## Author-dedicated to the public domain

| Poem id | Author | Status |
| --- | --- | --- |
| `sentinelas_fonotaticos_fronteira` | Lumen Pink (project author, living) | Synthetic phonotactic sentinel verses **dedicated to the public domain by the author** on 2026-12-12. Anyone may copy, modify and redistribute them for any purpose, without attribution. |
| `sentinelas_elisao_ternaria`, `sentinelas_hiato_sinerese`, `sentinelas_martelo_agalopado` | Lumen Pink (project author, living) | Same dedication, 2026-12-12 (#34 expansion). |

## Kept with unverified provenance (needs confirmation)

These entries are attributed to a tradition or to an unnamed adapter.
Exact-phrase web searches on 2026-12-12 found no published source, which
suggests project-written fixtures in traditional forms, but that is not
proof. They are **not** claimed to be public domain or traditional until
their provenance is confirmed by the maintainer; if any turns out to be a
third-party text or translation, it must be licensed or removed.

| Poem id | Attribution in corpus | Concern |
| --- | --- | --- |
| `spenseriano_nome_areia` | Synthetic adaptation of Edmund Spenser (died 1599), *Amoretti* LXXV | No published Lusophone adaptation with this title was located in #34; adapter unknown, not claimed as public domain |
| `sonetilha_lirica` | Synthetic fixture, no source located | Exact-title and phrase searches in #34 found no published poem with this title |
| `septilha_cordel_linhas` | Synthetic fixture, no source located | Exact-title and phrase searches in #34 found only the septilha genre, no such poem |
| `galope_beira_mar_calunga` | Synthetic fixture, no source located | See #34 provenance attempts below; eneasyllabic décima, not a hendecasyllabic galope |

## Everything else

All remaining named authors died in 1955 or earlier (the most recent are
Fernando Pessoa, died 1935, and Florbela Espanca, died 1930), so their
texts are in the public domain in Brazil. Modernized spelling in some
transcriptions does not create new rights over the underlying text.
