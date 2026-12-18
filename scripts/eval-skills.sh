#!/usr/bin/env bash
#
# Eval de acionamento das skills de um pack: para cada pedido de
# packs/<pack>/evals/skills.tsv, pergunta ao Claude Code (com o pack
# carregado) qual skill ele invocaria e compara com a esperada. Mede se as
# descriptions levam à skill certa, em especial depois de encurtá-las. Gasta
# tokens, por isso fica fora do `make check`.
#
# Uso: scripts/eval-skills.sh [pack]   (padrão: gamedev; modelo em EVAL_MODEL)

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

pack="${1:-gamedev}"
model="${EVAL_MODEL:-sonnet}"
cases="packs/$pack/evals/skills.tsv"
plugin_dir="$PWD/packs/$pack"

[[ -f "$cases" ]] || {
  echo "sem casos em $cases" >&2
  exit 1
}

# Roda fora do repositório para o CLAUDE.md daqui não influenciar a escolha.
workdir="$(mktemp -d)"
trap 'rm -rf "$workdir"' EXIT

total=0
hits=0
while IFS=$'\t' read -r expected request; do
  [[ -z "$expected" || "$expected" == \#* ]] && continue
  total=$((total + 1))
  prompt="Sem executar nada, diga qual skill da ferramenta Skill você invocaria primeiro para o pedido abaixo. Responda só o nome exato (com o prefixo do plugin, se houver) ou 'nenhuma' se nenhuma skill do plugin '$pack' se aplica.

Pedido: $request"
  answer="$(cd "$workdir" && claude -p --model "$model" --plugin-dir "$plugin_dir" "$prompt" </dev/null 2>/dev/null | tail -1 | tr -d '`*. ' || true)"
  # Aceita a resposta com ou sem o prefixo "<pack>:"; outra skill, de outro
  # plugin ou global, conta como "nenhuma" para o pack.
  got="${answer#"$pack":}"
  [[ "$answer" == *:* && "$answer" != "$pack":* ]] && got="nenhuma"
  if [[ "$got" == "$expected" ]]; then
    hits=$((hits + 1))
    echo "ok      $expected"
  else
    echo "ERRO    esperado $expected, veio '${answer:-<vazio>}': $request"
  fi
done <"$cases"

echo "skills: $hits/$total"
((hits == total))
