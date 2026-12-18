# Regras de Git – Commits, Branches e PRs

Siga ao fazer commit, criar branch ou abrir PR/MR, inclusive quando eu pedir
só "faz o commit" ou "abre uma branch": analise as mudanças, escolha o tipo e
gere a mensagem ou o nome nesse padrão. O hook `guarda-git` bloqueia o que
fugir e explica o erro.

## Commits

[Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/):
`<tipo>(escopo opcional): descrição`, em português, descrição em minúsculo,
curta e sem ponto final.

- **Verbo no presente, 3ª pessoa:** `adiciona`, `corrige`, `remove`,
  `arquiva` (ex.: `feat(inventario): adiciona pilha de itens`).
- **Tipos:** `feat`, `fix`, `docs`, `style`, `refactor`, `test`, `chore`,
  `perf`, `build`, `ci`.
- **Escopo:** o módulo ou a área tocada (`inventario`, `openspec`). Se o
  projeto definir uma lista de escopos, use só os dela.
- **Corpo:** quando o porquê não for óbvio pelo título, deixe uma linha em
  branco e escreva um parágrafo curto com o porquê, não o quê.
- **Quebra de compatibilidade:** `!` depois do tipo ou escopo
  (`feat(api)!: ...`) e rodapé `BREAKING CHANGE: <o que quebra>`.
- **Um commit por mudança lógica:** não misture refactor com feature, nem
  formatação em massa com lógica.
- **Stage pelo nome:** adicione os arquivos da mudança pelo caminho. Não use
  `git add -A` nem `git add .` sem conferir o `git status` antes.

Nunca adicione `Co-Authored-By`, outra linha de co-autoria nem linha de
atribuição (como "Generated with Claude Code").

## Branches

`tipo/descricao-da-branch`, em português, kebab-case, sem acento nem `ç`
(quebra scripts, shells e CI). Prefixos: `feat/`, `fix/`, `refactor/`,
`docs/`, `test/`, `chore/`, `hotfix/`.

## PRs e MRs

- Título no mesmo padrão do commit.
- Descrição com o que muda, por quê e como foi verificado (comandos e
  resultado).
- Nunca linha de co-autoria nem de atribuição ao Claude, nem na descrição
  nem nos comentários.
