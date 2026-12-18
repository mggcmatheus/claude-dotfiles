#!/usr/bin/env bash
#
# Junta a memória automática de cada projeto entre os perfis do Claude Code.
#
# Cada perfil (~/.claude, ~/.claude-<nome>) guarda a memória em
# projects/<projeto>/memory, então o mesmo projeto vira memórias separadas por
# conta. Este script move o conteúdo para
# ${XDG_DATA_HOME:-~/.local/share}/claude-memoria/<projeto> (fora do
# repositório: a memória traz dados do projeto) e troca cada memory/ por um
# link para lá. O que existia no perfil vai para
# <perfil>/backups/memoria-<data>/<projeto>.
#
# Só mexe em projeto que aparece em 2 ou mais perfis, ou que já tem pasta
# canônica (para pegar um perfil novo). Se o mesmo arquivo tiver conteúdo
# diferente em dois perfis, o projeto é pulado e listado: junte à mão, e
# rode de novo. É seguro repetir.
#
# Uso: memoria-compartilhada.sh [--aplicar]   (sem a flag, só mostra o plano)

set -euo pipefail

aplicar=0
[[ "${1:-}" != --aplicar ]] || aplicar=1

dados="${XDG_DATA_HOME:-$HOME/.local/share}/claude-memoria"
data="$(date +%Y%m%d-%H%M%S)"

perfis=()
for p in "$HOME/.claude" "$HOME"/.claude-*; do
  if [[ -d "$p/projects" ]]; then
    perfis+=("$p")
  fi
done
((${#perfis[@]} > 0)) || {
  echo "nenhum perfil do Claude Code encontrado em $HOME"
  exit 0
}

# Quantos perfis têm cada projeto.
declare -A contagem=()
for p in "${perfis[@]}"; do
  for d in "$p"/projects/*/; do
    [[ -d "$d" ]] || continue
    slug="$(basename "$d")"
    contagem[$slug]=$((${contagem[$slug]:-0} + 1))
  done
done

problemas=0

while IFS= read -r slug; do
  canon="$dados/$slug"
  if ((contagem[$slug] < 2)) && [[ ! -d "$canon" ]]; then
    continue
  fi

  fontes=() # perfis com memory/ de verdade (a juntar)
  alvos=()  # perfis que terminam com link para a pasta canônica
  pular=0
  for p in "${perfis[@]}"; do
    pasta="$p/projects/$slug"
    [[ -d "$pasta" ]] || continue
    memoria="$pasta/memory"
    if [[ -L "$memoria" ]]; then
      if [[ "$(readlink "$memoria")" != "$canon" ]]; then
        echo "PULADO   $slug: $memoria é link para outro lugar"
        pular=1
      fi
    else
      alvos+=("$p")
      if [[ -d "$memoria" ]]; then
        fontes+=("$p")
      fi
    fi
  done
  if ((pular)); then
    problemas=1
    continue
  fi
  if ((${#alvos[@]} == 0)); then
    continue
  fi

  # Conflito: mesmo caminho com conteúdo diferente entre perfis (ou com a
  # pasta canônica).
  conflitos=()
  rels=()
  if ((${#fontes[@]} > 0)); then
    mapfile -t rels < <(
      for p in "${fontes[@]}"; do
        (cd "$p/projects/$slug/memory" && find . -type f | sed 's|^\./||')
      done | sort -u
    )
  fi
  for rel in "${rels[@]}"; do
    cands=()
    if [[ -f "$canon/$rel" ]]; then
      cands+=("$canon/$rel")
    fi
    for p in "${fontes[@]}"; do
      if [[ -f "$p/projects/$slug/memory/$rel" ]]; then
        cands+=("$p/projects/$slug/memory/$rel")
      fi
    done
    for c in "${cands[@]:1}"; do
      if ! cmp -s "${cands[0]}" "$c"; then
        conflitos+=("$rel")
        break
      fi
    done
  done
  if ((${#conflitos[@]} > 0)); then
    echo "CONFLITO $slug: junte à mão (${conflitos[*]})"
    problemas=1
    continue
  fi

  echo "JUNTAR   $slug: ${#fontes[@]} perfil(is) com memória, ${#alvos[@]} para linkar -> $canon"

  ((aplicar)) || continue

  mkdir -p "$canon"
  for p in "${fontes[@]}"; do
    cp -a --no-clobber "$p/projects/$slug/memory/." "$canon/"
  done
  # Só troca por link depois de conferir que tudo que existia está na canônica.
  for rel in "${rels[@]}"; do
    for p in "${fontes[@]}"; do
      f="$p/projects/$slug/memory/$rel"
      if [[ -f "$f" ]] && ! cmp -s "$f" "$canon/$rel"; then
        echo "ERRO     $slug: $rel não foi copiado; nada foi trocado" >&2
        exit 1
      fi
    done
  done
  for p in "${alvos[@]}"; do
    memoria="$p/projects/$slug/memory"
    if [[ -d "$memoria" ]]; then
      mkdir -p "$p/backups/memoria-$data"
      mv "$memoria" "$p/backups/memoria-$data/$slug"
    fi
    ln -s "$canon" "$memoria"
  done
done < <(printf '%s\n' "${!contagem[@]}" | sort)

if ((! aplicar)); then
  echo "(simulação: nada foi alterado; use --aplicar)"
fi
exit "$problemas"
