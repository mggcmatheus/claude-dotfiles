# RTK - Rust Token Killer

Proxy de CLI que corta a saída dos comandos. O hook do Claude Code reescreve
`git status` para `rtk git status` sozinho.

## Sem filtro

- `rtk bypass <cmd>`: roda o comando sem filtro e continua contando no
  `rtk gain`. É a forma padrão.
- `rtk proxy <cmd>`: alias depreciado do `bypass`. Só use em versão antiga
  que não tenha `bypass`.
- `RTK_DISABLED=1 <cmd>`: pula o RTK naquele comando, sem rastrear. Plano B
  se o `bypass` não funcionar com algum comando.

## Armadilhas (rtk 0.45 a 1.3)

- **`rtk grep` em pasta precisa de `-r`:** `rtk grep "padrão" src` chama o
  `grep` sem recursão e falha com "É um diretório". Use
  `rtk grep -rn "padrão" src`.
- **`rtk find <pasta>` devolve caminho relativo à pasta buscada**
  (`rtk find services -name X` imprime `server/...`, sem o `services/`), e
  sem quebra de linha no fim. Para usar o caminho em outro comando, busque a
  partir de `.` (`rtk find . -name X`) ou use `rtk bypass find`.
- **`rtk grep` corta cada linha em ~80 caracteres** (termina em `...`) e
  limita o total de resultados. Em arquivo com linhas longas (listas de
  caminhos, markdown gerado), o caminho some e o agente repete a busca. Use
  `rtk bypass grep -n -A4 "padrão" arquivo`, que devolve a linha inteira.
- **`bypass`/`proxy` aceitam só um comando simples:** sem pipe, `&&` ou `;`
  dentro. Para cortar a saída, faça o pipe por fora:
  `rtk bypass dotnet test 2>&1 | tail -n 100`.
