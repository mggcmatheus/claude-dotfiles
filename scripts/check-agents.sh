#!/usr/bin/env bash
#
# Valida o frontmatter dos subagentes da base e dos packs. Não há schema
# publicado para esse formato, então os campos são conferidos aqui: um valor
# inválido em model/effort faz o Claude Code ignorar o campo em silêncio, e
# uma skill ou ferramenta com nome errado some do agente sem aviso.

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

errors=0
fail() {
  echo "ERRO $1: $2" >&2
  errors=$((errors + 1))
}

# Imprime o valor de um campo do frontmatter (entre os dois primeiros "---").
field() {
  awk -v key="$2" '
    NR == 1 && $0 != "---" { exit }
    NR > 1 && $0 == "---" { exit }
    index($0, key ": ") == 1 { print substr($0, length(key) + 3); exit }
  ' "$1"
}

# Imprime um item por linha de um campo de lista, aceitando as duas formas
# usadas nos agentes: "tools: Bash, Read" e a lista YAML com "  - item".
list_field() {
  awk -v key="$2" '
    NR == 1 && $0 != "---" { exit }
    NR > 1 && $0 == "---" { exit }
    inlist && /^ +- / { sub(/^ +- +/, ""); print; next }
    { inlist = 0 }
    index($0, key ":") == 1 {
      rest = substr($0, length(key) + 2)
      gsub(/^ +| +$/, "", rest)
      if (rest == "") { inlist = 1; next }
      n = split(rest, parts, ",")
      for (i = 1; i <= n; i++) { gsub(/^ +| +$/, "", parts[i]); print parts[i] }
    }
  ' "$1"
}

# Ferramentas nativas aceitas em tools/disallowedTools. Ferramenta nova do
# Claude Code entra aqui quando algum agente passar a usá-la.
KNOWN_TOOLS=" Agent Bash Edit Glob Grep LSP NotebookEdit Read Skill Task TodoWrite WebFetch WebSearch Write "
WRITE_TOOLS="Write Edit NotebookEdit"
# Toda description entra no contexto de cada sessão com o agente ativo.
MAX_DESCRIPTION=400

for file in claude/agents/*.md packs/*/agents/*.md; do
  name="$(field "$file" name)"
  model="$(field "$file" model)"
  effort="$(field "$file" effort)"
  description="$(field "$file" description)"

  [[ "$(head -1 "$file")" == "---" ]] || fail "$file" "sem frontmatter"
  [[ "$name" == "$(basename "$file" .md)" ]] || fail "$file" "name '$name' diferente do nome do arquivo"
  [[ -n "$description" ]] || fail "$file" "sem description"
  ((${#description} <= MAX_DESCRIPTION)) ||
    fail "$file" "description com ${#description} caracteres (máximo $MAX_DESCRIPTION)"

  # Agente da base usa claude/skills/; agente de pack, as skills do pack.
  skills_dir="$(dirname "$(dirname "$file")")/skills"
  while read -r skill; do
    # "plugin:skill" vem de outro plugin e não dá para conferir aqui.
    [[ -z "$skill" || "$skill" == *:* ]] && continue
    [[ -f "$skills_dir/$skill/SKILL.md" ]] || fail "$file" "skill inexistente: '$skill'"
  done < <(list_field "$file" skills)

  for key in tools disallowedTools; do
    while read -r tool; do
      [[ -z "$tool" || "$tool" == mcp__* ]] && continue
      # "Bash(git diff:*)" restringe a ferramenta; vale o nome antes do "(".
      [[ "$KNOWN_TOOLS" == *" ${tool%%(*} "* ]] || fail "$file" "ferramenta desconhecida em $key: '$tool'"
    done < <(list_field "$file" "$key")
  done

  # Bloquear só parte das ferramentas de escrita deixa o agente editar pela
  # outra; quem bloqueia uma bloqueia as três.
  disallowed=" $(list_field "$file" disallowedTools | tr '\n' ' ') "
  blocked=0
  for tool in $WRITE_TOOLS; do
    [[ "$disallowed" == *" $tool "* ]] && blocked=$((blocked + 1))
  done
  ((blocked == 0 || blocked == 3)) ||
    fail "$file" "disallowedTools bloqueia só parte de: $WRITE_TOOLS"

  case "$model" in
    "" | haiku | sonnet | opus | fable | inherit | claude-*) ;;
    *) fail "$file" "model inválido: '$model'" ;;
  esac
  case "$effort" in
    "" | low | medium | high | xhigh | max) ;;
    *) fail "$file" "effort inválido: '$effort'" ;;
  esac
done

if ((errors > 0)); then
  exit 1
fi
echo "ok      agentes"
