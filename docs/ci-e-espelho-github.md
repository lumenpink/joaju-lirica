# CI e espelho no GitHub

Contrato permanente de como a CI do joaju-lirica se divide entre as duas
forjas. Parte da migração de CI externa (onda 2, ticket #52), no desenho
fechado da fábrica: checks fora de casa, publicação em casa.

## Canônica

A forja canônica é a Gambi (`gambi.2lp.in/lumen/joaju-lirica`): tickets,
PRs, ciclo cccp e releases nascem e fecham lá. O GitHub
(`github.com/lumenpink/joaju-lirica`) é espelho público (vitrine) e runner
externo de checks, alimentado por push mirror da Gambi (conferido
sincronizado na main `ed502e2` em 2026-12-16).

Issues e PRs vivem na Gambi; merge é ato exclusivo da forja.

## Workflows

- `.forgejo/workflows/ci.yml` — workflow canônico da Gambi. O job
  `check-and-test` confere formatação (`cargo fmt --check`), roda clippy
  com `-D warnings`, a suíte (`cargo test`), a auditoria da cascata
  GitOps (`tests/audit_gitops_cascade.sh`) e o `cccp check --strict`.
  O job `publish-and-cascade` — publish da crate pro registro da Gambi e
  aviso ao Kombinat — só roda em push pra main ou tag, com credencial
  interna da fábrica: é publicação interna e continua exclusivo deste
  arquivo.
- `.github/workflows/ci.yml` — espelho de checks pro GitHub Actions.
  Contém **somente** os passos de verificação do job canônico, na mesma
  ordem e com os mesmos comandos, rodando no contêiner
  `ghcr.io/lumenpink/gost-ci-cross:latest` (a mesma imagem hermética,
  publicada no GHCR pela família gost-ci), sem segredos e sem nenhum
  passo de publicação ou cascata. O job tem a guarda
  `if: github.server_url == 'https://github.com'`: se a Forgejo ler este
  arquivo pelo fallback, o job é pulado sem custo. Logo após o checkout,
  o passo `git config --global --add safe.directory "$GITHUB_WORKSPACE"`
  registra o workspace pro git do contêiner (sem isso ele recusa o
  diretório por *dubious ownership* no passo do `cccp check`).

A imagem dos dois jobs do workflow canônico também passa a ser lida do
GHCR (`ghcr.io/lumenpink/gost-ci-cross:latest`, mesma tag `latest`): o
host muda, a imagem é a mesma, e o publish continua em casa.

O Actions do espelho precisa estar habilitado no GitHub (repo criado por
push mirror nasce com Actions desabilitado; habilitado via API em
2026-12-16).

## Dependências

O `Cargo.toml` não tem dependências internas da fábrica: tudo é público
do crates.io, então o runner do GitHub resolve as dependências sem
nenhum token. O passo "Configure Cargo Registries" do canônico, que
injeta o token de leitura do registro quando ele existe, **não** é
replicado no espelho: nenhum segredo mora no workflow do espelho. O
registro da Gambi continua sendo o destino do publish da crate (job
canônico) e o barramento da cascata do Kombinat.

## Regra de sincronia

Quem muda os passos de verificação muda os dois arquivos no mesmo ciclo,
mantendo comandos e ordem idênticos. Os passos de publish e de aviso à
cascata (`cargo publish`, notify do Kombinat) existem só no workflow
canônico. O teste de contrato `tests/github_workflow_test.rs` trava essa
equivalência.
