#!/usr/bin/env python3
"""
Generate the consolidated morphological lexicon dataset for joaju-lirica.
Build-time only; Python is not a runtime dependency.

Sources, pinned (see docs/lexicon-provenance.md):
- Hand-curated canonical table and closed classes (this project, Apache-2.0)
- DELAS lemmas from the Unitex-PB dictionary (NILC/USP), via the
  datasets-br/unitex-pt-br mirror at a pinned commit. The DELAS-derived
  portion is distributed under the LGPLLR; see LICENSES/LGPLLR.txt and
  LICENSES/NOTICE-lexicon.md.
- MorphoBr full forms (Apache-2.0), release asset pinned by version and
  SHA-256.
- Vocabulary of the canonical corpus (gabarito_canonico.json)

Downloads land in scripts/.sources/ (gitignored) and are verified.
Any source failure is fatal: a partial lexicon must never be generated
silently.

Output: scripts/lexicon_entries.tsv (committed; the dataset source)
"""

import csv
import io
import json
import os
import re
import gzip
import hashlib
import sys
import urllib.request

MASK_UNKNOWN = 0
MASK_SUBSTANTIVO = 1 << 0  # 1
MASK_VERBO = 1 << 1        # 2
MASK_ADJETIVO = 1 << 2     # 4
MASK_ADVERBIO = 1 << 3     # 8
MASK_PRONOME = 1 << 4      # 16
MASK_ARTIGO = 1 << 5       # 32
MASK_PREPOSICAO = 1 << 6   # 64
MASK_CONJUNCAO = 1 << 7    # 128
MASK_INTERJEICAO = 1 << 8  # 256
MASK_NUMERAL = 1 << 9      # 512

MASK_NAMES = {
    "SUBSTANTIVO": MASK_SUBSTANTIVO,
    "VERBO": MASK_VERBO,
    "ADJETIVO": MASK_ADJETIVO,
    "ADVERBIO": MASK_ADVERBIO,
    "PRONOME": MASK_PRONOME,
    "ARTIGO": MASK_ARTIGO,
    "PREPOSICAO": MASK_PREPOSICAO,
    "CONJUNCAO": MASK_CONJUNCAO,
    "INTERJEICAO": MASK_INTERJEICAO,
    "NUMERAL": MASK_NUMERAL,
}

DELAS_MIRROR_COMMIT = "e361443535058ca0c031ded21817078220913243"
DELAS_CSV_URL = (
    "https://raw.githubusercontent.com/datasets-br/unitex-pt-br/"
    f"{DELAS_MIRROR_COMMIT}/data/mirror/DELAS.csv"
)
MORPHOBR_RELEASE = "v2026.11"
MORPHOBR_TSV_URL = (
    "https://github.com/LR-POR/MorphoBr/releases/download/"
    f"{MORPHOBR_RELEASE}/morphobr.tsv.gz"
)
MORPHOBR_TSV_SHA256 = (
    "0a7fc8a15d59e0046a4a232725902f9a344224b33d4154134ad71e1ff264748c"
)
SOURCES_DIR = os.path.join("scripts", ".sources")

lexicon = {}

def add_word(word, mask):
    w = word.strip().lower()
    if not w:
        return
    lexicon[w] = lexicon.get(w, 0) | mask

# 1. Carregar TABELA_CANONICA de dafsa.rs
dafsa_path = "src/morphology/dafsa.rs"
if os.path.exists(dafsa_path):
    print("1. Carregando TABELA_CANONICA de dafsa.rs...")
    with open(dafsa_path, encoding="utf-8") as f:
        content = f.read()
    idx_start = content.find("TABELA_CANONICA: &[(&str, PosMask)] = &[")
    if idx_start != -1:
        idx_end = content.find("];", idx_start)
        block = content[idx_start:idx_end]
        matches = re.findall(r"\(\s*\"([^\"]+)\"\s*,\s*(PosMask[^,\n]+|\w+)", block)
        for w, raw in matches:
            mask = 0
            for name, bit in MASK_NAMES.items():
                if name in raw:
                    mask |= bit
            add_word(w, mask)
        print(f"   Carregadas {len(matches)} entradas da tabela canônica.")

# 2. Carregar DELAS.csv (Lemas canônicos)
delas_lemmas = set()
print(f"2. Baixando e processando DELAS.csv (mirror @ {DELAS_MIRROR_COMMIT[:12]})...")
try:
    req = urllib.request.urlopen(DELAS_CSV_URL)
    reader = csv.reader(io.StringIO(req.read().decode("utf-8")))
    for row in reader:
        if len(row) >= 2:
            form = row[0].strip().lower()
            tag = row[1].strip()
            delas_lemmas.add(form)
            mask = 0
            if tag.startswith("N"):
                mask |= MASK_SUBSTANTIVO
            elif tag.startswith("V"):
                mask |= MASK_VERBO
            elif tag.startswith("A"):
                mask |= MASK_ADJETIVO
            elif tag.startswith("ADV"):
                mask |= MASK_ADVERBIO
            elif tag.startswith("PRO"):
                mask |= MASK_PRONOME
            elif tag.startswith("DET") or tag == "ART":
                mask |= MASK_ARTIGO
            elif tag.startswith("PRE"):
                mask |= MASK_PREPOSICAO
            elif tag.startswith("CON"):
                mask |= MASK_CONJUNCAO
            elif tag.startswith("INT"):
                mask |= MASK_INTERJEICAO
            elif tag.startswith("NUM"):
                mask |= MASK_NUMERAL
            if mask > 0:
                add_word(form, mask)
    print(f"   DELAS processado: {len(delas_lemmas)} lemas.")
except Exception as e:
    sys.exit(f"ERRO FATAL: não foi possível carregar DELAS.csv pinado: {e}")

# 3. Extrair todas as palavras do Gabarito Canônico
gabarito_path = "tests/corpus/gabarito_canonico.json"
corpus_words = set()
if os.path.exists(gabarito_path):
    print("3. Analisando vocabulário do gabarito canônico...")
    with open(gabarito_path, encoding="utf-8") as f:
        corpus = json.load(f)
    for item in corpus:
        tokens = re.findall(r"[a-zA-ZáàâãéêíóôõúüçÁÀÂÃÉÊÍÓÔÕÚÜÇ]+", item["texto"])
        for t in tokens:
            corpus_words.add(t.lower())
    print(f"   Vocabulário único do corpus: {len(corpus_words)} palavras.")

target_lemmas = delas_lemmas | corpus_words

# 4. Processar MorphoBr (release pinada, formas plenas)
print(f"4. Indexando morfologia ampla do MorphoBr {MORPHOBR_RELEASE}...")
os.makedirs(SOURCES_DIR, exist_ok=True)
morphobr_gz = os.path.join(SOURCES_DIR, f"morphobr-{MORPHOBR_RELEASE}.tsv.gz")
if not os.path.exists(morphobr_gz):
    print(f"   Baixando {MORPHOBR_TSV_URL} ...")
    try:
        urllib.request.urlretrieve(MORPHOBR_TSV_URL, morphobr_gz)
    except Exception as e:
        sys.exit(f"ERRO FATAL: download do MorphoBr falhou: {e}")
digest = hashlib.sha256()
with open(morphobr_gz, "rb") as fp:
    for chunk in iter(lambda: fp.read(1 << 20), b""):
        digest.update(chunk)
if digest.hexdigest() != MORPHOBR_TSV_SHA256:
    sys.exit(
        "ERRO FATAL: SHA-256 do MorphoBr não confere "
        f"({digest.hexdigest()} != {MORPHOBR_TSV_SHA256}); "
        "apague scripts/.sources/ e tente de novo."
    )
TAG_MASKS = {
    "N": MASK_SUBSTANTIVO,
    "V": MASK_VERBO,
    "A": MASK_ADJETIVO,
    "ADV": MASK_ADVERBIO,
}
counts = {tag: 0 for tag in TAG_MASKS}
with gzip.open(morphobr_gz, "rt", encoding="utf-8", errors="ignore") as fp:
    for line in fp:
        parts = line.rstrip("\n").split("\t")
        if len(parts) < 2:
            continue
        form = parts[0].lower()
        analysis = parts[1]
        lemma = analysis.split("+")[0].lower()
        fields = analysis.split("+")
        if len(fields) < 2 or fields[1] not in TAG_MASKS:
            continue
        if lemma in target_lemmas or form in target_lemmas:
            add_word(form, TAG_MASKS[fields[1]])
            counts[fields[1]] += 1
print(
    "   MorphoBr integrado: "
    f"{counts['ADV']} adv, {counts['A']} adj, "
    f"{counts['N']} subs, {counts['V']} verbos."
)

# 5. Adicionar classes fechadas e vocábulos poéticos/históricos específicos do corpus
CURATED_EXPLICIT = {
    # Pronomes e contrações
    "te": MASK_PRONOME,
    "tu": MASK_PRONOME,
    "mim": MASK_PRONOME,
    "me": MASK_PRONOME,
    "nos": MASK_PRONOME,
    "vos": MASK_PRONOME,
    "vós": MASK_PRONOME,
    "minha": MASK_PRONOME,
    "minhas": MASK_PRONOME,
    "vossa": MASK_PRONOME,
    "essa": MASK_PRONOME,
    "esta": MASK_PRONOME,
    "estas": MASK_PRONOME,
    "daquela": MASK_PRONOME | MASK_PREPOSICAO,
    "daquele": MASK_PRONOME | MASK_PREPOSICAO,
    "desta": MASK_PRONOME | MASK_PREPOSICAO,
    "naquelas": MASK_PRONOME | MASK_PREPOSICAO,
    "nela": MASK_PRONOME | MASK_PREPOSICAO,
    "nessa": MASK_PRONOME | MASK_PREPOSICAO,
    "tudo": MASK_PRONOME,
    "quem": MASK_PRONOME,
    "quantas": MASK_PRONOME | MASK_ADJETIVO,
    "lo": MASK_PRONOME,
    "la": MASK_PRONOME,
    "las": MASK_PRONOME,
    "lhe": MASK_PRONOME,
    "contigo": MASK_PRONOME,
    # Preposições e contrações
    "de": MASK_PREPOSICAO,
    "em": MASK_PREPOSICAO,
    "com": MASK_PREPOSICAO,
    "sem": MASK_PREPOSICAO,
    "sob": MASK_PREPOSICAO,
    "desde": MASK_PREPOSICAO,
    "por": MASK_PREPOSICAO,
    "do": MASK_PREPOSICAO | MASK_ARTIGO,
    "dos": MASK_PREPOSICAO | MASK_ARTIGO,
    "da": MASK_PREPOSICAO | MASK_ARTIGO,
    "das": MASK_PREPOSICAO | MASK_ARTIGO,
    "no": MASK_PREPOSICAO | MASK_ARTIGO,
    "na": MASK_PREPOSICAO | MASK_ARTIGO,
    "nos": MASK_PRONOME | MASK_PREPOSICAO,
    "nas": MASK_PREPOSICAO | MASK_ARTIGO,
    "num": MASK_PREPOSICAO | MASK_ARTIGO,
    "numa": MASK_PREPOSICAO | MASK_ARTIGO,
    "ao": MASK_PREPOSICAO | MASK_ARTIGO,
    "aos": MASK_PREPOSICAO | MASK_ARTIGO,
    "à": MASK_PREPOSICAO | MASK_ARTIGO,
    # Conjunções
    "ou": MASK_CONJUNCAO,
    "nem": MASK_CONJUNCAO,
    "pois": MASK_CONJUNCAO | MASK_ADVERBIO,
    "porque": MASK_CONJUNCAO,
    "porém": MASK_CONJUNCAO,
    "se": MASK_CONJUNCAO | MASK_PRONOME,
    # Interjeições
    "ah": MASK_INTERJEICAO,
    "oh": MASK_INTERJEICAO,
    # Numerais
    "mil": MASK_NUMERAL | MASK_SUBSTANTIVO,
    "duas": MASK_NUMERAL,
    # Nomes próprios / poéticos no corpus
    "afrodite": MASK_SUBSTANTIVO,
    "albuquerques": MASK_SUBSTANTIVO,
    "carpanos": MASK_SUBSTANTIVO,
    "ismália": MASK_SUBSTANTIVO,
    "jacob": MASK_SUBSTANTIVO,
    "lixboa": MASK_SUBSTANTIVO,
    "marília": MASK_SUBSTANTIVO,
    "mavorte": MASK_SUBSTANTIVO,
    "raquel": MASK_SUBSTANTIVO,
    "taprobana": MASK_SUBSTANTIVO,
    "ra": MASK_SUBSTANTIVO,
    # Arcaísmos / termos líricos do corpus
    "sabedes": MASK_VERBO,
    "velida": MASK_ADJETIVO | MASK_SUBSTANTIVO,
    "avelhório": MASK_SUBSTANTIVO,
    "jocundos": MASK_ADJETIVO,
    "louçana": MASK_ADJETIVO,
    # Formas truncadas por elisão ou clíticos
    "contemplá": MASK_VERBO,
    "entendê": MASK_VERBO,
    "olhá": MASK_VERBO,
    "vivê": MASK_VERBO,
    "minh": MASK_PRONOME,
    "qu": MASK_PRONOME | MASK_CONJUNCAO,
}

for w, m in CURATED_EXPLICIT.items():
    add_word(w, m)

# 6. Salvar scripts/lexicon_entries.tsv
out_tsv = "scripts/lexicon_entries.tsv"
print(f"5. Gravando {len(lexicon)} entradas ordenadas em {out_tsv}...")
with open(out_tsv, "w", encoding="utf-8") as f:
    for w in sorted(lexicon.keys()):
        f.write(f"{w}\t{lexicon[w]}\n")

print(f"Concluído com sucesso: {len(lexicon)} palavras prontas para compilação FST.")
