#!/usr/bin/env bash
#
# Soma os tokens por agente (principal e subagentes) nos transcritos dos
# perfis do Claude Code, para ver onde o consumo está antes de otimizar.
#
# Lê projects/<projeto>/<sessão>.jsonl (agente principal) e
# projects/<projeto>/<sessão>/subagents/agent-*.jsonl (o tipo vem do
# .meta.json ao lado). A mesma resposta aparece em várias linhas do
# transcrito (streaming); cada uma é contada uma vez, pelo id da mensagem.
#
# São tokens, não custo: o preço por token muda com o modelo e com a
# categoria (cache lido é bem mais barato que entrada nova).
#
# Uso: uso-por-agente.sh [dias]   (padrão 7)

set -euo pipefail

dias="${1:-7}"
[[ "$dias" =~ ^[0-9]+$ ]] || {
  echo "uso: $0 [dias]" >&2
  exit 2
}
command -v jq >/dev/null || {
  echo "uso-por-agente: jq ausente" >&2
  exit 1
}

# Uma linha por arquivo: agente, modelo, respostas, entrada, saída, cache
# lido e cache criado.
resumo_arquivo() {
  jq -nr --arg agente "$2" '
    reduce (inputs | select(.message.usage != null and .message.model != "<synthetic>")) as $m
      ({usos: {}, modelo: ""};
       .usos[$m.message.id // $m.uuid] = $m.message.usage
       | .modelo = ($m.message.model // .modelo))
    | [$agente, .modelo, (.usos | length),
       ([.usos[].input_tokens // 0] | add // 0),
       ([.usos[].output_tokens // 0] | add // 0),
       ([.usos[].cache_read_input_tokens // 0] | add // 0),
       ([.usos[].cache_creation_input_tokens // 0] | add // 0)]
    | @tsv' "$1"
}

coleta() {
  local perfil arquivo meta tipo
  for perfil in "$HOME/.claude" "$HOME"/.claude-*; do
    [[ -d "$perfil/projects" ]] || continue
    while IFS= read -r arquivo; do
      case "$arquivo" in
        */subagents/agent-*.jsonl)
          meta="${arquivo%.jsonl}.meta.json"
          tipo=subagente
          if [[ -f "$meta" ]]; then
            tipo="$(jq -r '.agentType // "subagente"' "$meta")"
          fi
          resumo_arquivo "$arquivo" "$tipo"
          ;;
        */subagents/*) ;;
        *) resumo_arquivo "$arquivo" principal ;;
      esac
    done < <(find "$perfil/projects" -name '*.jsonl' -mtime "-$dias" \
      \( -path '*/subagents/agent-*.jsonl' -o -regex '.*/projects/[^/]*/[^/]*\.jsonl' \))
  done
}

# Soma por agente e modelo.
somar() {
  awk -F'\t' '
    $3 == 0 { next }
    {
      k = $1 "\t" $2
      resp[k] += $3; ent[k] += $4; sai[k] += $5; lido[k] += $6; criado[k] += $7
    }
    END {
      for (k in resp) {
        printf "%s\t%d\t%d\t%d\t%d\t%d\n", k, resp[k], ent[k], sai[k], lido[k], criado[k]
      }
    }'
}

formatar() {
  awk -F'\t' -v dias="$dias" '
    function linha(a, m, r, e, s, l, c) {
      printf "%-22s %-26s %9s %12s %12s %14s %14s\n", a, m, r, e, s, l, c
    }
    BEGIN {
      printf "Últimos %d dias, em tokens (cache lido custa bem menos que entrada nova)\n\n", dias
      linha("agente", "modelo", "respostas", "entrada", "saída", "cache lido", "cache criado")
    }
    {
      linha($1, $2, $3, $4, $5, $6, $7)
      tr += $3; te += $4; ts += $5; tl += $6; tc += $7
    }
    END { linha("TOTAL", "", tr, te, ts, tl, tc) }'
}

# Ordena pela coluna de saída (a 5ª), do maior para o menor.
coleta | somar | sort -t"$(printf '\t')" -k5,5nr | formatar
