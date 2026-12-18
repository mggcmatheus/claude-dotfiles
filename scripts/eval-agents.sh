#!/usr/bin/env bash
#
# Eval de roteamento dos agentes de um pack: para cada pedido de
# packs/<pack>/evals/roteamento.tsv, pergunta ao Claude Code (com o pack
# carregado) qual subagente ele acionaria e compara com o esperado. Mede se
# as descriptions levam ao agente certo. Gasta tokens, por isso fica fora do
# `make check`; rode quando agente ou description mudar.
#
# Uso: scripts/eval-agents.sh [pack]   (padrão: gamedev; modelo em EVAL_MODEL)

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

pack="${1:-gamedev}"
model="${EVAL_MODEL:-sonnet}"
cases="packs/$pack/evals/roteamento.tsv"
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
  prompt="Sem executar nada, diga qual subagent type da ferramenta Agent você acionaria para o pedido abaixo. Responda só o nome exato (com o prefixo do plugin, se houver) ou 'nenhum' se faria você mesmo.

Pedido: $request"
  answer="$(cd "$workdir" && claude -p --model "$model" --plugin-dir "$plugin_dir" "$prompt" </dev/null 2>/dev/null | tail -1 | tr -d '`*. ' || true)"
  # Aceita a resposta com ou sem o prefixo "<pack>:".
  if [[ "${answer#"$pack":}" == "$expected" ]]; then
    hits=$((hits + 1))
    echo "ok      $expected"
  else
    echo "ERRO    esperado $expected, veio '${answer:-<vazio>}': $request"
  fi
done <"$cases"

echo "roteamento: $hits/$total"
((hits == total))
