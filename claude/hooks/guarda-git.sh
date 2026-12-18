#!/usr/bin/env bash
#
# Hook PreToolUse (Bash) da base. Confere sem modelo o que dá para checar das
# regras de Git do autor (claude/rules/git.md). Vale para qualquer agente.
#
# Bloqueia (saída 2):
# - `git commit` com mensagem fora de Conventional Commits (tipo permitido,
#   descrição em minúsculo e sem ponto final), com linha Co-Authored-By ou
#   com linha de atribuição ("Generated with Claude Code").
# - `gh pr create|edit|comment` e `glab mr create|update|note` com linha de
#   co-autoria ou de atribuição no texto.
# - criação de branch (`git checkout -b`, `git switch -c`, `git branch <nome>`,
#   `git worktree add -b`) fora de `tipo/descricao-em-kebab-case`, sem acento.
# - `git add` de .env (exceto .env.example/.sample/.template) e de creds.txt.
#
# É rede de segurança contra engano, não sandbox: se não conseguir extrair a
# mensagem (substituição de comando, editor), deixa passar. Sem jq, também
# deixa passar. GUARDA_GIT_OFF=1 desliga, para repositório com outra convenção.

set -euo pipefail

# Em locale UTF-8, `[a-z]` casa letra acentuada (ordem de collation) e deixaria
# passar branch com acento.
export LC_ALL=C

input="$(cat)"

# Roda em toda chamada de Bash; checar o texto antes evita subir o jq nas que
# não têm git, gh nem glab.
[[ "$input" == *git* || "$input" == *gh* || "$input" == *glab* ]] || exit 0
[[ "${GUARDA_GIT_OFF:-0}" != 1 ]] || exit 0
command -v jq >/dev/null || exit 0

[[ "$(jq -r '.tool_name // ""' <<<"$input")" == Bash ]] || exit 0
cmd="$(jq -r '.tool_input.command // ""' <<<"$input")"

block() {
  echo "guarda git: $1" >&2
  exit 2
}

commit_re='^(feat|fix|docs|style|refactor|test|chore|perf|build|ci)(\([a-z0-9][a-z0-9._/,-]*\))?!?: [^[:space:][:upper:]]'
branch_re='^(feat|fix|refactor|docs|test|chore|hotfix)/[a-z0-9]+(-[a-z0-9]+)*$'
commit_encontrado=0
pr_encontrado=0

coautoria_re='co-authored-by'
atribuicao_re='generated with \[?claude|claude\.(ai|com)/(code|claude-code)|noreply@anthropic\.com'

checa_autoria() {
  local onde="$1"
  grep -Eiq "$coautoria_re" <<<"$cmd" &&
    block "$onde sem linha Co-Authored-By nem outra de co-autoria"
  grep -Eiq "$atribuicao_re" <<<"$cmd" &&
    block "$onde sem linha de atribuição ao Claude (\"Generated with Claude Code\" e afins)"
  return 0
}

checa_commit() {
  checa_autoria commit

  local rest="${cmd#*commit}" subject="" marker_re="<<-?[[:space:]]*[\"']?[A-Za-z_]+"

  # Mensagem por heredoc: o assunto é a primeira linha não vazia depois do
  # marcador (`-m "$(cat <<'EOF'`).
  subject="$(awk -v re="$marker_re" 'found && NF { print; exit } $0 ~ re { found = 1 }' <<<"$rest")"

  if [[ -z "$subject" ]]; then
    local flag='(^|[[:space:]])(-[a-zA-Z]*m|--message)[[:space:]=]*'
    if [[ "$rest" =~ ${flag}\"([^\"]*)\" ]]; then
      subject="${BASH_REMATCH[3]}"
    elif [[ "$rest" =~ ${flag}\'([^\']*)\' ]]; then
      subject="${BASH_REMATCH[3]}"
    elif [[ "$rest" =~ ${flag}([^[:space:]\"\'\$\`]+) ]]; then
      subject="${BASH_REMATCH[3]}"
    fi
  fi

  subject="${subject%%$'\n'*}"
  subject="${subject#"${subject%%[![:space:]]*}"}"
  # Sem mensagem no comando (--amend, -F, editor) ou montada por substituição.
  # shellcheck disable=SC2016  # o `$(` é literal: procuramos o texto
  [[ -n "$subject" && "$subject" != *'$('* && "$subject" != *'`'* ]] || return 0
  [[ "$subject" =~ ^(Merge|Revert|fixup!|squash!|amend!)([[:space:]]|$) ]] && return 0

  [[ "$subject" =~ $commit_re ]] ||
    block "mensagem fora do padrão: '$subject'. Use '<tipo>(escopo opcional): descrição', em português, com a descrição em minúsculo, curta e sem ponto final. Tipos: feat, fix, docs, style, refactor, test, chore, perf, build, ci."
  [[ "$subject" != *. ]] ||
    block "a descrição do commit não leva ponto final: '$subject'"
}

checa_branch() {
  local name="$1"
  [[ "$name" =~ $branch_re ]] ||
    block "branch '$name' fora do padrão. Use 'tipo/descricao-em-kebab-case', em português, sem acento nem ç. Prefixos: feat/, fix/, refactor/, docs/, test/, chore/, hotfix/."
}

# Procura o valor que vem depois de uma das flags (`-b nome`).
valor_da_flag() {
  local want="$1" i
  shift
  for ((i = 1; i < $#; i++)); do
    if [[ "${!i}" == "$want" ]]; then
      local next=$((i + 1))
      echo "${!next}"
      return 0
    fi
  done
  return 1
}

checa_segmento() {
  local -a t
  read -ra t <<<"${1//[\"\']/}"
  # Pula atribuições de ambiente (`GIT_DIR=x git ...`); o comando é git só se
  # for a primeira palavra, o que descarta `echo "git commit ..."`.
  local i=0
  while [[ "${t[i]:-}" =~ ^[A-Za-z_][A-Za-z0-9_]*= ]]; do
    i=$((i + 1))
  done
  # O hook do RTK reescreve `git ...` para `rtk git ...`; vale o mesmo, e
  # também para `rtk bypass` e o alias antigo `rtk proxy`.
  if [[ "${t[i]:-}" == rtk ]]; then
    i=$((i + 1))
    [[ "${t[i]:-}" != bypass && "${t[i]:-}" != proxy ]] || i=$((i + 1))
  fi

  # PR/MR: o texto é conferido depois, no comando inteiro.
  if [[ "${t[i]:-}" == gh && "${t[i + 1]:-}" == pr ]]; then
    [[ "${t[i + 2]:-}" =~ ^(create|edit|comment)$ ]] && pr_encontrado=1
    return 0
  fi
  if [[ "${t[i]:-}" == glab && "${t[i + 1]:-}" == mr ]]; then
    [[ "${t[i + 2]:-}" =~ ^(create|update|note)$ ]] && pr_encontrado=1
    return 0
  fi

  [[ "${t[i]:-}" == git ]] || return 0

  # Pula as opções globais (`-C dir`, `-c k=v`, `--no-pager`,
  # `--git-dir=x`...) até o subcomando.
  i=$((i + 1))
  while [[ "${t[i]:-}" == -* ]]; do
    case "${t[i]}" in
      -C | -c | --git-dir | --work-tree | --namespace) i=$((i + 2)) ;;
      *) i=$((i + 1)) ;;
    esac
  done
  local sub="${t[i]:-}"
  local -a args=("${t[@]:i+1}")
  local name=""

  case "$sub" in
    commit)
      commit_encontrado=1
      ;;
    checkout)
      name="$(valor_da_flag -b "${args[@]}" || valor_da_flag -B "${args[@]}" || true)"
      ;;
    switch)
      name="$(valor_da_flag -c "${args[@]}" || valor_da_flag -C "${args[@]}" || valor_da_flag --create "${args[@]}" || true)"
      if [[ -z "$name" ]]; then
        local a
        for a in "${args[@]}"; do
          [[ "$a" == --create=* ]] && name="${a#--create=}"
        done
      fi
      ;;
    worktree)
      [[ "${args[0]:-}" == add ]] && name="$(valor_da_flag -b "${args[@]}" || true)"
      ;;
    branch)
      # Só `git branch <nome>` cria; qualquer flag (-d, -m, -a, --list...)
      # é outra operação.
      if ((${#args[@]} > 0)) && [[ "${args[0]}" != -* && "${args[*]}" != *" -"* ]]; then
        name="${args[0]}"
      fi
      ;;
    add)
      local arg base
      for arg in "${args[@]}"; do
        [[ "$arg" == -* ]] && continue
        base="${arg##*/}"
        if [[ "$base" == creds.txt ]] ||
          { [[ "$base" =~ ^\.env(\.[A-Za-z0-9_-]+)*$ ]] && [[ ! "$base" =~ \.(example|sample|template)$ ]]; }; then
          block "segredo não vai para commit: git add $arg"
        fi
      done
      ;;
  esac

  [[ -z "$name" ]] || checa_branch "$name"
}

while IFS= read -r segmento; do
  checa_segmento "$segmento"
done < <(sed -E 's/(&&|\|\||;|\|)/\n/g' <<<"$cmd")

if ((commit_encontrado)); then
  checa_commit
fi
if ((pr_encontrado)); then
  checa_autoria "PR/MR"
fi

exit 0
