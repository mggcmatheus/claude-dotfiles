#!/usr/bin/env bash
# uso: testa-guarda-git.sh <hook>  — imprime código de saída por caso
hook="$1"
caso() {
  local esperado="$1" cmd="$2"
  local out code
  out="$(jq -n --arg c "$cmd" '{tool_name:"Bash",tool_input:{command:$c}}' | bash "$hook" 2>&1)"; code=$?
  local ok=OK; [[ "$code" == "$esperado" ]] || ok=FALHA
  printf '%-5s esperado=%s obtido=%s  %s\n' "$ok" "$esperado" "$code" "$cmd"
  [[ "$ok" == FALHA && -n "$out" ]] && printf '      %s\n' "$out"
}
caso 0 'git commit -m "feat(api): adiciona rota"'
caso 0 'git commit -m "feat(api)!: remove rota antiga"'
caso 2 'git commit -m "Feat: adiciona"'
caso 2 'git commit -m "feat: Adiciona rota"'
caso 2 'git commit -m "feat: adiciona rota."'
caso 2 'git commit -m "feat: x" -m "Co-Authored-By: a <a@b>"'
caso 2 'git --no-pager commit -m "Adiciona coisa"'
caso 2 'rtk bypass git commit -m "Adiciona coisa"'
caso 2 'rtk proxy git commit -m "Adiciona coisa"'
caso 2 'git commit -m "feat: adiciona" -m "Generated with [Claude Code](https://claude.com/claude-code)"'
caso 2 'git checkout -b Feature/Nova'
caso 0 'git checkout -b feat/nova-coisa'
caso 2 'git switch --create=errada'
caso 2 'git checkout -b feat/ação'
caso 2 'git add .env'
caso 0 'git add .env.example'
caso 0 'git checkout'
caso 0 'echo "git commit -m Errado"'
caso 2 'gh pr create --title "feat: x" --body "Generated with [Claude Code](https://claude.com/claude-code)"'
caso 0 'gh pr create --title "feat: x" --body "muda x"'
caso 0 'git log --grep=commit'
caso 0 'git add commit.txt && git commit -m "docs: adiciona nota"'
caso 0 "git commit -m \"\$(cat <<'EOF2'
feat: adiciona coisa

corpo
EOF2
)\""
caso 2 "git commit -m \"\$(cat <<'EOF2'
Adiciona coisa
EOF2
)\""
caso 0 'git switch --create=feat/certa'
caso 0 'git -C /tmp --no-pager commit -m "fix: corrige x"'
caso 0 'rtk bypass git status'
caso 2 'glab mr create --description "Co-Authored-By: x"'
caso 0 'git status'
caso 0 'ls high'
