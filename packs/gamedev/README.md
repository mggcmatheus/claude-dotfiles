# Pack gamedev

Skills, agentes e uma guarda de permissões para desenvolvimento de jogos
(servidor autoritativo em .NET, cliente Unity, mundo e narrativa). É
genérico: não conhece um projeto específico, e as regras do repositório
sempre prevalecem sobre o que está aqui.

## Conteúdo

- `skills/`: conhecimento de domínio, acionado pela `description`
  (engenharia, mundo, narrativa e operações).
- `agents/`: especialistas que carregam as skills do domínio. Revisores e
  arquiteto são só leitura; os criativos só gravam propostas.
- `hooks/guarda-agentes.sh`: aplica por agente o que o frontmatter não
  expressa (revisor sem escrita nem mudança de git; criativo só grava em
  pasta de proposta). É rede de segurança contra engano, não sandbox.
- `.lsp.json` e `requisitos.json`: LSP de C# (Roslyn) e pré-requisitos
  (`dotnet`, `jq`), que o app dotfiles instala.
- `evals/`: `roteamento.tsv` (agente certo para o pedido) e `skills.tsv`
  (skill certa para o pedido). Rodam com `make agents-eval` e
  `make skills-eval`; gastam tokens.

## Ficha do projeto

O pack não sabe os comandos, os orçamentos nem a política de cada projeto.
Quem informa é a ficha `.claude/gamedev.md` na raiz do projeto, a partir de
`modelo-gamedev.md`. Os agentes a leem quando existe. Ela traz comandos de
teste, orçamentos, docs de referência, regras de revisão por área e o que é
conteúdo privado.

Para o hook, o `.claude/gamedev.json` aceita pastas de proposta além de
qualquer `propostas/`:

```json
{ "pastas_propostas": ["docs/gdd/rascunhos"] }
```

## Regras por área, sem agentes duplicados

O pack é o único dono dos agentes de jogo; o projeto não cria agente
paralelo. O que é específico de um projeto (por exemplo, o checklist de
determinismo ou as ADRs de contrato) vai em documentos apontados pela ficha,
numa tabela "área do diff, agente do pack, documento". Os agentes
`game-code-reviewer`, `protocol-reviewer`, `canon-keeper` e
`unity-test-runner` leem o documento da área antes de trabalhar, e ele
prevalece sobre o método geral. O modelo mais forte para uma área se pede na
chamada (`model: "opus"`), e a ficha diz quando.

## LSP de C#

O Roslyn precisa de `.csproj` para enxergar o código. No cliente Unity eles
só existem depois de o editor gerá-los; sem eles, os agentes avisam e usam
busca de texto. Skills não repetem essa instrução: ela fica nos agentes que
editam ou revisam C#.

## Instalação

O pack é ativado por projeto pelo app dotfiles (`claude plugin install
gamedev@dotfiles --scope local`). A versão instalada fica numa cópia em
`~/.claude/plugins/cache`: depois de mudar o pack, suba a `version` em
`.claude-plugin/plugin.json` e rode `claude plugin update gamedev@dotfiles`
em cada projeto, ou use a tela Packs do app, que avisa versão defasada.

## Verificação

`make check` valida manifestos, frontmatter dos agentes e o hook
(`scripts/check-hooks.sh`). Os evals ficam fora dele.
