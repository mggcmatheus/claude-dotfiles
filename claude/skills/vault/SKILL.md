---
name: vault
description: >
  Guarda documentos e conhecimentos no vault do Obsidian em ~/knowledge. Use
  quando o usuário pedir para salvar, guardar, arquivar ou "mandar para o vault"
  um documento, análise, proposta, levantamento ou anotação gerada na conversa
  (ex.: "salva isso no vault", "guarda essa proposta", "/vault"), para
  oficializar uma nota que está em _Entrada/ ("oficializa", "move para o lugar
  certo") ou para gerar o HTML de uma nota do vault.
---

# Vault de conhecimento

Vault: `~/knowledge` (Obsidian + git). A organização oficial e o frontmatter
estão no `~/knowledge/README.md`; leia antes de oficializar.

O fluxo tem dois passos. Nada vai direto para a estrutura oficial.

## 1. Salvar (entrada)

Quando o usuário julgar algo relevante, salve em `~/knowledge/_Entrada/`:

1. A fonte é sempre um `.md`. Se só existir HTML, ou o conteúdo estiver só na
   conversa, escreva o `.md` primeiro.
2. Nome do arquivo: título legível, como as demais notas do vault
   (`Proposta de Esteira de Entrega.md`), sem data no nome.
3. Copie, não mova: o original no repositório continua onde estava.
4. Adicione o frontmatter mínimo, preservando o que já existir:
   ```yaml
   ---
   tipo: proposta          # ver tipos no README do vault
   status: rascunho
   origem: infra-producao/docs/proposta-esteira-entrega.md   # de onde veio
   salvo: 2026-12-01
   ---
   ```
5. Diagrama de fluxo em texto (setas `──►` dentro de bloco de código) vira
   bloco ` ```fluxo ` (sintaxe abaixo), para o HTML desenhar o SVG.
6. Gere o HTML ao lado só se o usuário pedir ou se já existia HTML na origem.
7. Não atualize o índice do README nesta etapa.

## 2. Oficializar

Quando o usuário disser que o documento foi oficializado:

1. Escolha a pasta pela regra do README (um sistema → pasta do sistema; vários
   → `Trabalho/Engenharia/`; projeto grande → subpasta com `README.md`).
   Se houver dúvida real entre duas pastas, pergunte.
2. Mova com `git mv` (ou `mv`, se ainda não versionado) o `.md` e o HTML, se
   houver.
3. Complete o frontmatter do padrão do README (`tipo`, `sistema`, `repos`,
   `status`, `atualizado`) e remova `salvo`.
4. Adicione o link `[[Título]]` na seção certa do `README.md` do vault e
   atualize o `atualizado` dele.
5. Regere o HTML se existir.

## Gerar HTML

```bash
python3 -I ~/.claude/skills/vault/gerar_html.py "<nota>.md" "<nota>.html"
```

O HTML fica ao lado do `.md`, com o mesmo nome. É autocontido (CSS, menu
lateral pelos `##`, modo escuro, impressão). O título da página é o primeiro
`#`. Nunca edite o HTML à mão: edite o `.md` e regere.

### Bloco `fluxo`

````
```fluxo
Branch curta | feat/*, fix/*, hotfix/* | sai da main
> abre MR
Ambiente do MR | preview efêmero | testes + E2E
> merge
*Produção | promoção manual | IMAGE_TAG imutável
= 1-2 | imagem do MR, destruída ao fechar
```
````

- Linha de caixa: `Título | linha | linha` (até 3 linhas de apoio).
  `*` no início destaca a caixa.
- `> rótulo`: seta entre a caixa anterior e a próxima.
- `= i-j | texto`: faixa tracejada embaixo das caixas i a j (começa em 1).

## Git e confidencialidade

- Commit local ao final de cada etapa, só com os caminhos alterados,
  em Conventional Commits em português (`docs(vault): salva proposta de ...`).
- **Não faça push.** O remoto é um GitHub pessoal; documentos da empresa
  (infraestrutura, regras de negócio, dados de ensaio ou pesquisa) não devem
  sair para lá sem o usuário confirmar. Se ele pedir push, alerte sobre o risco
  de propriedade intelectual antes.
- Não copie para o vault `.env`, senhas, tokens, IPs com credencial nem dados
  confidenciais de P&D (fórmulas, linhagens, sequências, resultados de ensaio);
  use placeholders.
