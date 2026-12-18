#!/usr/bin/env bash
#
# Testa a guarda de permissões do pack gamedev com chamadas simuladas: cada
# caso diz se o hook deve permitir (0) ou bloquear (2) a ferramenta.

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

hook="packs/gamedev/hooks/guarda-agentes.sh"
cwd="/projeto"
errors=0

# expect <saída esperada> <agente> <ferramenta> <campo do tool_input> <valor>
expect() {
  local want="$1" agent="$2" tool="$3" key="$4" value="$5" got=0
  jq -n --arg a "$agent" --arg t "$tool" --arg k "$key" --arg v "$value" --arg c "$cwd" \
    '{agent_type: $a, tool_name: $t, cwd: $c, tool_input: {($k): $v}}' |
    "$hook" 2>/dev/null || got=$?
  if [[ "$got" != "$want" ]]; then
    echo "ERRO hook: $agent $tool '$value': esperado $want, veio $got" >&2
    errors=$((errors + 1))
  fi
}

R=gamedev:game-code-reviewer
expect 0 "$R" Bash command "git diff main...HEAD"
expect 0 "$R" Bash command "rg -n Random src 2>/dev/null | head"
expect 0 "$R" Bash command "dotnet test --filter Combat >/dev/null 2>&1"
expect 2 "$R" Bash command "rm -rf build"
expect 2 "$R" Bash command "echo x > src/a.cs"
expect 2 "$R" Bash command "sed -i s/a/b/ src/a.cs"
expect 2 "$R" Bash command "git checkout -- src"
expect 2 "$R" Bash command "cd src && git -C .. commit -m x"
expect 2 gamedev:game-architect Bash command "cat a | tee b"
# O texto entre aspas e os subcomandos de git que só leem não são escrita.
expect 0 "$R" Bash command "rg -n \"a->b\" src"
expect 0 "$R" Bash command "jq '.a > 1' x.json"
expect 0 "$R" Bash command "git branch --show-current"
expect 0 "$R" Bash command "git branch -a | head"
expect 0 "$R" Bash command "git stash list"
expect 0 "$R" Bash command "git tag -l 'v*'"
expect 0 "$R" Bash command "git worktree list"
expect 2 "$R" Bash command "git branch -D velha"
expect 2 "$R" Bash command "git branch nova"
expect 2 "$R" Bash command "git stash pop"
expect 2 "$R" Bash command "git tag v1.0"
expect 2 "$R" Bash command "git worktree add ../x"
expect 2 "$R" Bash command "dotnet test > saida.txt"
# Outros agentes e o agente principal não passam pela guarda.
expect 0 gamedev:game-server-engineer Bash command "rm -rf build"
expect 0 "" Bash command "rm -rf build"
expect 0 outro-plugin:game-code-reviewer Bash command "rm -rf build"

C=gamedev:worldbuilder
expect 0 "$C" Write file_path "/projeto/docs/propostas/povo-do-deserto.md"
expect 0 "$C" Edit file_path "docs/propostas/povo-do-deserto.md"
expect 2 "$C" Write file_path "/projeto/docs/lore/canone.md"
expect 2 "$C" Write file_path "/projeto/docs/propostas/../lore/canone.md"
expect 2 "$C" Write file_path "/outro/propostas/x.md"
expect 0 "$C" Read file_path "/projeto/docs/lore/canone.md"

# Pasta de proposta configurada pelo projeto em .claude/gamedev.json.
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/.claude"
echo '{"pastas_propostas": ["docs/gdd/rascunhos"]}' >"$tmp/.claude/gamedev.json"
cwd="$tmp"
expect 0 "$C" Write file_path "$tmp/docs/gdd/rascunhos/guilda.md"
expect 2 "$C" Write file_path "$tmp/docs/gdd/oficial/guilda.md"
expect 2 "$C" Write file_path "$tmp/docs/gdd/rascunhos/../oficial/guilda.md"

# Guarda de Git da base: commit, branch e `git add` de segredo.
hook="claude/hooks/guarda-git.sh"
cwd="/projeto"
expect 0 "" Bash command "git commit -m 'feat(auth): adiciona login com google'"
expect 0 "" Bash command 'git commit -m "fix: corrige cálculo do período"'
expect 0 "" Bash command "git commit -am 'chore(deps)!: sobe o dotnet'"
expect 0 "" Bash command "git -C app commit -m 'docs: atualiza readme' && git status"
expect 0 "" Bash command 'git add a.cs && git commit -m "test(server): cobre o tick"'
expect 0 "" Bash command "git commit --amend --no-edit"
expect 0 "" Bash command "git commit -F mensagem.txt"
# shellcheck disable=SC2016  # o `$(` é literal: o hook recebe o texto cru
expect 0 "" Bash command 'git commit -m "$(gerar_mensagem)"'
expect 0 "" Bash command 'git commit -m "Revert \"feat: x\""'
expect 0 "" Bash command "git commit -m 'Merge branch main'"
expect 0 "" Bash command "git commit --fixup abc123"
expect 2 "" Bash command "git commit -m 'Adiciona login'"
expect 2 "" Bash command "git commit -m 'feat: Adiciona login'"
expect 2 "" Bash command "git commit -m 'feature: adiciona login'"
expect 2 "" Bash command "git commit -m 'feat: adiciona login.'"
expect 2 "" Bash command "git commit -m 'feat adiciona login'"
expect 2 "" Bash command 'git commit -m "fix: corrige" -m "Co-Authored-By: Alguém <a@b.c>"'
# Mensagem por heredoc: vale o assunto, na primeira linha depois do marcador.
heredoc_ok=$'git commit -m "$(cat <<\'EOF\'\nfeat(api): expõe o período fértil\n\ncorpo longo.\nEOF\n)"'
heredoc_ruim=$'git commit -m "$(cat <<\'EOF\'\nAdiciona o período fértil\nEOF\n)"'
heredoc_coautor=$'git commit -m "$(cat <<\'EOF\'\nfix: x\n\nCo-Authored-By: Alguém\nEOF\n)"'
expect 0 "" Bash command "$heredoc_ok"
expect 2 "" Bash command "$heredoc_ruim"
expect 2 "" Bash command "$heredoc_coautor"
# Só `git commit` é conferido; o texto em outro comando não conta.
expect 0 "" Bash command "echo 'git commit -m Adiciona'"
expect 0 "" Bash command "grep -rn 'Co-Authored-By' docs"
expect 0 "" Bash command "git log --oneline"

expect 0 "" Bash command "git checkout -b feat/login-google"
expect 0 "" Bash command "git checkout -b fix/calculo-periodo-fertil origin/main"
expect 0 "" Bash command "git switch -c refactor/organizacao-services"
expect 0 "" Bash command "git branch hotfix/corrige-tick"
expect 0 "" Bash command "git worktree add -b docs/guia-novo ../guia"
expect 0 "" Bash command "git checkout main"
expect 0 "" Bash command "git checkout -- src/a.cs"
expect 0 "" Bash command "git switch main"
expect 0 "" Bash command "git branch -D velha"
expect 0 "" Bash command "git branch --show-current"
expect 0 "" Bash command "git branch -a | head"
expect 0 "" Bash command "git branch -m antiga nova"
expect 2 "" Bash command "git checkout -b Feature/Login"
expect 2 "" Bash command "git checkout -b feat/integração"
expect 2 "" Bash command "git checkout -b feat/login_google"
expect 2 "" Bash command "git checkout -b minha-branch"
expect 2 "" Bash command "git switch -c feature/login"
expect 2 "" Bash command "git branch teste"
expect 2 "" Bash command "cd app && git checkout -b wip"
expect 2 "" Bash command "git worktree add -b ajuste ../x"

expect 2 "" Bash command "git add .env"
expect 2 "" Bash command "git add src/a.cs config/.env.production"
expect 2 "" Bash command "git add -f creds.txt"
expect 0 "" Bash command "git add .env.example"
expect 0 "" Bash command "git add src/environment.ts"
expect 0 "" Bash command "git add -A"
GUARDA_GIT_OFF=1 expect 0 "" Bash command "git commit -m 'Adiciona login'"
# Comando já reescrito pelo hook do RTK e com variável de ambiente na frente.
expect 2 "" Bash command "rtk git commit -m 'Adiciona login'"
expect 2 "" Bash command "rtk proxy git checkout -b wip"
expect 2 "" Bash command "GIT_AUTHOR_NAME=x git commit -m 'Adiciona login'"
expect 0 "" Bash command "rtk git commit -m 'feat: adiciona login'"

# Detector de mascaramento, num repositório temporário com um teste e uma
# classe. Cada caso altera o diff, confere a saída e volta ao commit base.
am="$PWD/scripts/anti-mascaramento.sh"
rep="$tmp/mascaramento"
mkdir -p "$rep/src" "$rep/tests"
git -C "$rep" init -q
git -C "$rep" config user.email t@t
git -C "$rep" config user.name t
printf 'class A { }\n' >"$rep/src/A.cs"
printf '[Fact]\npublic void T() {\n  Assert.Equal(1, 1);\n  Assert.True(true);\n}\n' >"$rep/tests/ATests.cs"
git -C "$rep" add -A
git -C "$rep" commit -q -m base

# expect_mascaramento <regex esperado na saída> <descrição>
expect_mascaramento() {
  local want="$1" desc="$2" out
  out="$(cd "$rep" && "$am")"
  if ! grep -Eq "$want" <<<"$out"; then
    echo "ERRO anti-mascaramento: $desc: esperado /$want/, veio '$out'" >&2
    errors=$((errors + 1))
  fi
  git -C "$rep" checkout -q -- .
  git -C "$rep" clean -fdq
}
expect_mascaramento '^OK' "sem mudanças"
printf 'class A { int X; }\n' >"$rep/src/A.cs"
expect_mascaramento '^OK' "mudança comum em código"
printf '[Fact]\npublic void T() {\n  Assert.Equal(1, 1);\n}\n' >"$rep/tests/ATests.cs"
expect_mascaramento 'tests/ATests.cs: 1 asserções removidas e 0 adicionadas' "asserção removida"
printf '[Fact]\npublic void T() {\n  Assert.Equal(2, 2);\n  Assert.True(false);\n}\n' >"$rep/tests/ATests.cs"
expect_mascaramento '^OK' "asserção trocada por outra"
printf '[Fact]\n[Ignore]\npublic void T() {\n  Assert.Equal(1, 1);\n  Assert.True(true);\n}\n' >"$rep/tests/ATests.cs"
expect_mascaramento 'tests/ATests.cs:2: teste desligado' "teste ignorado"
printf '#pragma warning disable CS0168\nclass A { }\n' >"$rep/src/A.cs"
expect_mascaramento 'src/A.cs:1: aviso silenciado' "pragma disable"
rm "$rep/tests/ATests.cs"
expect_mascaramento 'tests/ATests.cs: arquivo de teste apagado' "teste apagado"
printf '// eslint-disable-next-line\nconst x = 1;\n' >"$rep/src/novo.ts"
expect_mascaramento 'src/novo.ts:1: lint silenciado' "arquivo novo não rastreado"

# Memória compartilhada entre perfis, com HOME falso: `-p` existe em 3 perfis,
# `-solo` em um só (não deve ser tocado) e `-c` tem o mesmo arquivo com
# conteúdo diferente (conflito).
mem="$PWD/scripts/memoria-compartilhada.sh"
casa="$tmp/memoria"
mkdir -p "$casa/.claude/projects/-p/memory" "$casa/.claude-1/projects/-p/memory" \
  "$casa/.claude-1/projects/-solo/memory" "$casa/.claude-3/projects/-p"
echo a >"$casa/.claude/projects/-p/memory/a.md"
echo b >"$casa/.claude-1/projects/-p/memory/b.md"
echo s >"$casa/.claude-1/projects/-solo/memory/s.md"
run_memoria() { HOME="$casa" XDG_DATA_HOME="$casa/dados" "$mem" "$@"; }

# check_memoria <descrição> <comando de teste...>
check_memoria() {
  local desc="$1"
  shift
  if ! "$@"; then
    echo "ERRO memória compartilhada: $desc" >&2
    errors=$((errors + 1))
  fi
}
saida="$(run_memoria)"
check_memoria "simulação mostra o plano" grep -q 'JUNTAR   -p' <<<"$saida"
check_memoria "simulação não altera" test -d "$casa/.claude/projects/-p/memory" -a ! -L "$casa/.claude/projects/-p/memory"
run_memoria --aplicar >/dev/null
check_memoria "perfil vira link" test -L "$casa/.claude/projects/-p/memory"
check_memoria "perfil sem memória também linka" test -L "$casa/.claude-3/projects/-p/memory"
check_memoria "canônica tem o arquivo do primeiro perfil" test -f "$casa/dados/claude-memoria/-p/a.md"
check_memoria "canônica tem o arquivo do segundo perfil" test -f "$casa/dados/claude-memoria/-p/b.md"
check_memoria "escrita pelo link chega na canônica" bash -c "echo c >'$casa/.claude-3/projects/-p/memory/c.md' && test -f '$casa/dados/claude-memoria/-p/c.md'"
check_memoria "projeto de um perfil só fica como está" test -d "$casa/.claude-1/projects/-solo/memory" -a ! -L "$casa/.claude-1/projects/-solo/memory"
check_memoria "original vai para backups" test -f "$casa/.claude/backups"/memoria-*/-p/a.md
saida="$(run_memoria --aplicar)"
check_memoria "repetir não junta de novo" bash -c "! grep -q JUNTAR <<<'$saida'"
mkdir -p "$casa/.claude/projects/-c/memory" "$casa/.claude-1/projects/-c/memory"
echo um >"$casa/.claude/projects/-c/memory/x.md"
echo dois >"$casa/.claude-1/projects/-c/memory/x.md"
status=0
saida="$(run_memoria --aplicar)" || status=$?
check_memoria "conflito sai com erro" test "$status" -eq 1
check_memoria "conflito é listado" grep -q 'CONFLITO -c' <<<"$saida"
check_memoria "conflito não altera" test ! -L "$casa/.claude/projects/-c/memory"

# Uso por agente: a mesma resposta em duas linhas (streaming) conta uma vez, e
# o subagente leva o tipo do .meta.json.
uso="$PWD/scripts/uso-por-agente.sh"
lar="$tmp/uso"
mkdir -p "$lar/.claude/projects/-p/s1/subagents"
cat >"$lar/.claude/projects/-p/s1.jsonl" <<'EOF'
{"uuid":"u1","message":{"id":"m1","model":"modelo-x","usage":{"input_tokens":1,"output_tokens":5,"cache_read_input_tokens":100,"cache_creation_input_tokens":10}}}
{"uuid":"u2","message":{"id":"m1","model":"modelo-x","usage":{"input_tokens":1,"output_tokens":9,"cache_read_input_tokens":100,"cache_creation_input_tokens":10}}}
{"uuid":"u3","message":{"id":"m2","model":"modelo-x","usage":{"input_tokens":2,"output_tokens":4,"cache_read_input_tokens":50,"cache_creation_input_tokens":0}}}
EOF
echo '{"uuid":"s1","message":{"id":"a1","model":"modelo-y","usage":{"input_tokens":3,"output_tokens":7,"cache_read_input_tokens":0,"cache_creation_input_tokens":0}}}' \
  >"$lar/.claude/projects/-p/s1/subagents/agent-a1.jsonl"
echo '{"agentType":"verificador"}' >"$lar/.claude/projects/-p/s1/subagents/agent-a1.meta.json"
saida="$(HOME="$lar" "$uso" 7)"
check_memoria "uso: principal sem contar duas vezes" grep -Eq '^principal +modelo-x +2 +3 +13 +150 +10$' <<<"$saida"
check_memoria "uso: subagente pelo tipo" grep -Eq '^verificador +modelo-y +1 +3 +7 +0 +0$' <<<"$saida"
check_memoria "uso: total" grep -Eq '^TOTAL +3 +6 +20 +150 +10$' <<<"$saida"

if ((errors > 0)); then
  exit 1
fi
echo "ok      hooks"
