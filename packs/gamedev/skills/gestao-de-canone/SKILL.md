---
name: gestao-de-canone
description: Tratar o cânone de um jogo - achar fontes aprovadas, separar proposta de decisão, checar cronologia e contradições, citar fontes. Use ao criar, revisar ou validar lore, mundo, personagens, missões ou texto que afirme fatos do universo do jogo.
---

# Gestão de cânone

Cânone é o que o projeto aprovou, não o que alguém escreveu. A forma como
o projeto registra e aprova o cânone prevalece sobre esta skill.

## Achar as fontes

1. Procure onde o projeto guarda lore e design: bíblia do mundo, pasta de
   lore, wiki no repositório, documentos com status.
2. Descubra **como o projeto marca o que é aprovado** (status no documento,
   pasta própria, ADR, instrução no `CLAUDE.md`/`AGENTS.md`). Com a
   convenção padrão abaixo, só `status: aprovado` é cânone.
3. Sem marca clara, diga isso e trate como cânone só o que o usuário
   indicar. Nunca presuma um mundo que o projeto não tem.

## Proposta x cânone

- Todo conteúdo novo é **proposta** até o usuário aprovar, inclusive o que
  você mesmo escreveu antes na conversa.
- Marque propostas explicitamente ao entregar. Não reescreva o texto
  aprovado; proponha a mudança ao lado.
- Proposta não aprovada não serve de prova contra outra.

## Convenção padrão

Se o projeto não definir outra, use esta:

- Cada documento de lore ou design tem no frontmatter
  `status: proposta | aprovado | obsoleto`. Só o usuário muda para
  `aprovado`.
- Propostas ficam numa pasta `propostas/` (ex.: `docs/propostas/`), um
  arquivo por proposta, com `status: proposta`, as fontes de cânone usadas e
  os conflitos conhecidos.
- Nos agentes criativos do pack, uma guarda de permissões só deixa gravar
  dentro de uma pasta `propostas/` do projeto; o resto do repositório é
  leitura.

## Checagens

| Tipo | O que conferir |
|---|---|
| Cronologia | datas, idades, duração de viagens, ordem de eventos |
| Causalidade | efeito sem causa, causa sem consequência, motivação de personagem |
| Fatos | nomes e grafias, geografia, regras do mundo (magia, tecnologia), relações entre personagens e facções |
| Conhecimento | personagem que sabe algo que não poderia saber naquele momento |

Separe **contradição** (as duas fontes não podem ser verdadeiras juntas) de
**ambiguidade** (dá para ler dos dois jeitos) e de **lacuna** (o cânone não
diz). Lacuna é espaço para proposta, não erro.

## Citar

Toda afirmação sobre o cânone cita a fonte (`arquivo:linha`) e um trecho
curto. Uma contradição cita as duas fontes. Gravidade: **quebra** (invalida
algo aprovado), **tensão** (exige explicação), **detalhe** (nome, data
menor).
