#!/usr/bin/env bash
#
# Procura no diff sinais de que um defeito foi mascarado em vez de corrigido
# (regra "nunca mascarar defeito" do CLAUDE.md global):
# - teste desligado ou apagado (Ignore, Skip, .skip, xit, .only, @Disabled);
# - menos asserções num arquivo de teste do que antes;
# - aviso, lint ou tipo silenciado (pragma disable, eslint-disable,
#   @ts-ignore, noqa, NoWarn, strict false, --no-verify, catch vazio).
#
# É informativo: sempre sai com 0 e imprime OK ou uma linha SUSPEITO por
# achado. Sinal não é prova (desligar um teste pode ser legítimo); quem decide
# é o agente principal, que lê o trecho.
#
# Uso: anti-mascaramento.sh [<base do diff>]   (padrão HEAD; ex.: main...HEAD)
# Com a base padrão, arquivos novos ainda não rastreados também entram.

set -euo pipefail

base="${1:-HEAD}"

git rev-parse --git-dir >/dev/null 2>&1 || {
  echo "anti-mascaramento: fora de um repositório git" >&2
  exit 0
}

diff_de_novos() {
  [[ "$base" == HEAD ]] || return 0
  local arquivo
  while IFS= read -r arquivo; do
    # --no-index sai com 1 quando há diferença, o caso normal aqui.
    git diff --no-index --no-color -U0 -- /dev/null "$arquivo" || true
  done < <(git ls-files --others --exclude-standard)
}

{
  git diff --no-color -U0 "$base" -- 2>/dev/null || true
  diff_de_novos
} | awk '
  function suspeito(motivo, trecho) {
    if (achados >= 40) return
    achados++
    printf "SUSPEITO %s:%d: %s: %s\n", file, linha_nova, motivo, substr(trecho, 1, 100)
  }

  function fecha_arquivo() {
    if (file != "" && is_test && removidas > adicionadas) {
      achados++
      printf "SUSPEITO %s: %d asserções removidas e %d adicionadas\n", file, removidas, adicionadas
    }
    removidas = 0
    adicionadas = 0
  }

  function regra_nova(re, m) {
    nregras++
    regra[nregras] = re
    motivo[nregras] = m
  }

  function confere_adicionada(texto,    i) {
    for (i = 1; i <= nregras; i++) {
      if (texto ~ regra[i]) {
        suspeito(motivo[i], texto)
        return
      }
    }
  }

  BEGIN {
    regra_nova("\\[(Ignore|Fact\\(Skip|Theory\\(Skip)", "teste desligado")
    regra_nova("Skip[ \t]*=[ \t]*\"", "teste desligado")
    regra_nova("(^|[^A-Za-z_])(it|test|describe)\\.(skip|only)\\(", "teste desligado ou focado")
    regra_nova("(^|[^A-Za-z_])x(it|describe|test)\\(", "teste desligado")
    regra_nova("@Disabled", "teste desligado")
    regra_nova("t\\.Skip\\(", "teste desligado")
    regra_nova("pytest\\.mark\\.(skip|xfail)", "teste desligado")
    regra_nova("#pragma warning disable", "aviso silenciado")
    regra_nova("eslint-disable", "lint silenciado")
    regra_nova("@ts-(ignore|nocheck|expect-error)", "tipo silenciado")
    regra_nova("#[ \t]*noqa", "lint silenciado")
    regra_nova("nolint", "lint silenciado")
    regra_nova("SuppressMessage", "aviso silenciado")
    regra_nova("<NoWarn>", "aviso silenciado")
    regra_nova("TreatWarningsAsErrors>[ \t]*false", "aviso deixou de ser erro")
    regra_nova("\"strict\"[ \t]*:[ \t]*false", "tipagem estrita desligada")
    regra_nova("--no-verify", "hook do git pulado")
    regra_nova("catch[ \t]*(\\([^)]*\\))?[ \t]*\\{[ \t]*\\}", "catch vazio")
    asserto = "Assert\\.|\\.Should|(^|[^A-Za-z_])expect\\(|(^|[^A-Za-z_])assert[A-Za-z_]*[ (]|\\.to(Be|Equal|Throw|Have|Contain)|EXPECT_|ASSERT_"
    teste = "([Tt]est|[Ss]pec|__tests__)"
  }

  /^diff --git/ {
    fecha_arquivo()
    file = ""
    old = ""
    em_cabecalho = 1
    next
  }

  em_cabecalho && /^--- / {
    old = substr($0, 5)
    sub(/^a\//, "", old)
    next
  }

  em_cabecalho && /^\+\+\+ / {
    novo = substr($0, 5)
    if (novo == "/dev/null") {
      if (old ~ teste) {
        achados++
        printf "SUSPEITO %s: arquivo de teste apagado\n", old
      }
      file = ""
      is_test = 0
    } else {
      sub(/^b\//, "", novo)
      file = novo
      is_test = (file ~ teste)
    }
    next
  }

  /^@@ / {
    em_cabecalho = 0
    s = $3
    sub(/^\+/, "", s)
    sub(/,.*/, "", s)
    linha_nova = s + 0
    next
  }

  em_cabecalho { next }

  /^\+/ {
    texto = substr($0, 2)
    confere_adicionada(texto)
    if (is_test && texto ~ asserto) adicionadas++
    linha_nova++
    next
  }

  /^-/ {
    texto = substr($0, 2)
    if (is_test && texto ~ asserto) removidas++
    next
  }

  END {
    fecha_arquivo()
    if (achados == 0) print "OK: nenhum sinal de mascaramento no diff"
  }
'
