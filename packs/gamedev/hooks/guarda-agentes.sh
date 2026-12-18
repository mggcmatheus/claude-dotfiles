#!/usr/bin/env bash
#
# Hook PreToolUse do pack gamedev: aplica, por agente, as permissões que o
# frontmatter não consegue expressar (o Claude Code ignora `hooks` no
# frontmatter de agente de plugin, mas o hook do plugin recebe `agent_type`).
#
# - Revisores e arquiteto: Bash sem escrita em arquivo nem mudança no git.
# - Criativos: Write/Edit só dentro de uma pasta `propostas/` do projeto ou
#   de uma pasta listada em `pastas_propostas` no `.claude/gamedev.json`.
#
# É rede de segurança contra engano, não sandbox: um comando ofuscado passa.
# Saída 2 bloqueia a chamada e devolve o stderr ao agente.

set -euo pipefail

input="$(cat)"

# O hook roda em toda chamada de Bash/Write/Edit; só agente deste pack
# interessa, e checar o texto antes evita subir o jq nas demais.
[[ "$input" == *gamedev:* ]] || exit 0

block() {
  echo "guarda gamedev: $1" >&2
  exit 2
}

if ! command -v jq >/dev/null; then
  # Sem jq não dá para ler a chamada; bloqueia só os agentes do pack.
  [[ "$input" == *'"agent_type":"gamedev:'* ]] && block "jq ausente; instale o jq (requisito do pack)"
  exit 0
fi

agent="$(jq -r '.agent_type // ""' <<<"$input")"
tool="$(jq -r '.tool_name // ""' <<<"$input")"

# Subcomandos do git que só leem, apesar de o nome sugerir escrita. O resto
# de branch/stash/tag/worktree é tratado como escrita.
git_prefix='(^|[;&|(`[:space:]])git[[:space:]]+(-C[[:space:]]+[^[:space:]]+[[:space:]]+)?'
git_leitura() {
  local cmd="$1"
  grep -Eq "${git_prefix}branch([[:space:]]*(\$|[;&|)])|[[:space:]]+(--list|--show-current|--contains|--merged|--no-merged|-[avrl]+([[:space:]]|\$)))" <<<"$cmd" && return 0
  grep -Eq "${git_prefix}stash[[:space:]]+(list|show)([[:space:]]|\$)" <<<"$cmd" && return 0
  grep -Eq "${git_prefix}tag([[:space:]]*(\$|[;&|)])|[[:space:]]+(-l|--list|-n)([[:space:]]|\$))" <<<"$cmd" && return 0
  grep -Eq "${git_prefix}worktree[[:space:]]+list([[:space:]]|\$)" <<<"$cmd" && return 0
  return 1
}

# O comando sem os redirecionamentos inofensivos (descartar saída e juntar
# stderr com stdout) e sem o texto entre aspas, para o teste de ">" não pegar
# "2>/dev/null" nem um padrão como rg '->'.
read_only_violation() {
  local cmd="$1"
  local cleaned
  cleaned="$(sed -E "s#\"[^\"]*\"##g; s#'[^']*'##g; s#[0-9&]*>>?[[:space:]]*/dev/null##g; s#[0-9]*>&[0-9]##g" <<<"$cmd")"
  [[ "$cleaned" == *">"* ]] && return 0
  grep -Eq '(^|[;&|(`[:space:]])(rm|rmdir|mv|cp|mkdir|touch|chmod|chown|ln|truncate|dd|tee|install|shred)([[:space:]]|$)' <<<"$cmd" && return 0
  grep -Eq '(^|[[:space:]])(sed|perl)[[:space:]]+(-[a-zA-Z]*i|--in-place)' <<<"$cmd" && return 0
  grep -Eq "${git_prefix}(add|am|apply|branch|checkout|cherry-pick|clean|commit|merge|mv|pull|push|rebase|reset|restore|revert|rm|stash|switch|tag|worktree)([[:space:]]|\$)" <<<"$cmd" &&
    ! git_leitura "$cmd" && return 0
  return 1
}

# Pastas de proposta além de qualquer `propostas/`, configuradas pelo projeto
# em `.claude/gamedev.json`: {"pastas_propostas": ["docs/gdd/rascunhos"]}.
dentro_de_pasta_configurada() {
  local raiz="$1" path="$2" config pasta
  config="$raiz/.claude/gamedev.json"
  [[ -f "$config" ]] || return 1
  while IFS= read -r pasta; do
    [[ -n "$pasta" ]] || continue
    [[ "$path" == "$(realpath -m -- "$raiz/$pasta")"/* ]] && return 0
  done < <(jq -r '.pastas_propostas[]? // empty' "$config" 2>/dev/null)
  return 1
}

case "${agent#gamedev:}" in
  game-architect | game-code-reviewer | protocol-reviewer)
    [[ "$agent" == gamedev:* && "$tool" == "Bash" ]] || exit 0
    cmd="$(jq -r '.tool_input.command // ""' <<<"$input")"
    if read_only_violation "$cmd"; then
      block "${agent#gamedev:} é só leitura; comando que escreve ou mexe no git não é permitido: $cmd"
    fi
    ;;
  game-designer | level-designer | worldbuilder | narrative-designer)
    [[ "$agent" == gamedev:* ]] || exit 0
    case "$tool" in
      Write | Edit | NotebookEdit) ;;
      *) exit 0 ;;
    esac
    cwd="$(jq -r '.cwd // ""' <<<"$input")"
    path="$(jq -r '.tool_input.file_path // .tool_input.notebook_path // ""' <<<"$input")"
    [[ "$path" == /* ]] || path="$cwd/$path"
    # Resolve "..", para "propostas/../canon/x.md" não passar.
    path="$(realpath -m -- "$path")"
    raiz="$(realpath -m -- "$cwd")"
    [[ -n "$cwd" && "$path" == "$raiz"/* ]] ||
      block "proposta fora do projeto: $path"
    [[ "$path" == */propostas/* ]] || dentro_de_pasta_configurada "$raiz" "$path" ||
      block "${agent#gamedev:} só grava propostas, numa pasta propostas/ do projeto (ex.: docs/propostas/) ou numa de pastas_propostas do .claude/gamedev.json; recusado: $path"
    ;;
esac

exit 0
