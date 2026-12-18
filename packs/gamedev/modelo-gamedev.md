# Ficha gamedev do projeto

Copie para `.claude/gamedev.md` na raiz do projeto e preencha. Mantenha
curta: é lida pelos agentes do pack no começo de cada tarefa, e o que o
`AGENTS.md` já diz fica lá, aqui só o que o pack precisa achar rápido.

## Comandos

- Teste rápido (o que mudou): `<comando>`
- Suíte inteira, no fim de um grupo de tarefas: `<comando>`
- Fuzz por semente / soak: `<comando>`
- Testes do cliente: `<comando>` (e se exige o editor aberto)
- Formatter e lint: `<comando>`

## Orçamentos e política de desempenho

- Tick do servidor: `<Hz e ms>`; snapshot: `<Hz>`; quadro alvo: `<ms, nível
  de qualidade>`
- Política: `<trava grosseira por change e passe final | meta fina por change>`
  e onde registrar os números

## Documentos de referência

Leia antes de mexer na área:

| Área | Documento |
|---|---|
| Simulação e ordem do tick | `<caminho>` |
| Netcode e protocolo | `<caminho>` |
| Persistência | `<caminho>` |
| Observabilidade | `<caminho>` |
| Cliente | `<caminho>` |

## Regras de revisão por área

O agente do pack lê o documento da área do diff antes de trabalhar, e ele
prevalece sobre o método geral. Escreva o documento no projeto (por
exemplo, em `.claude/gamedev/`).

| Área do diff | Agente do pack | Documento | Modelo |
|---|---|---|---|
| `<área>` | `<game-code-reviewer, protocol-reviewer, canon-keeper ou unity-test-runner>` | `<caminho>` | `<padrão ou model: "opus">` |

## Propostas e conteúdo privado

- Pasta onde os agentes criativos gravam propostas: `<caminho>` (declare
  também em `.claude/gamedev.json`, chave `pastas_propostas`, se o nome da
  pasta não for `propostas`)
- Frontmatter exigido nos documentos: `<campos>`
- Conteúdo privado, que proposta nenhuma pode copiar nem deixar deduzir:
  `<pastas ou documentos>`
- Quem publica o conteúdo de `docs/` (site, divulgação) e o que a checagem
  do projeto cobre: `<descrição>`
