---
name: simulacao-deterministica
description: Checklist de simulação determinística e autoritativa (tick fixo, sementes, ordem estável, tempo injetado, dessync). Use antes de revisar ou alterar código do servidor de jogo, do tick, das sessões, do mundo ou de regras compartilhadas com o cliente, mesmo sem citar "determinismo"; e para teste de simulação flaky, fuzz com semente ou replay divergente.
---

# Simulação determinística

Mesma entrada, mesma semente, mesmo resultado, em qualquer máquina e em
qualquer execução. É o que permite replay, fuzz por semente, predição do
cliente e reproduzir bug de jogador. As regras do repositório (`AGENTS.md`,
analisadores, `BannedSymbols`) prevalecem sobre esta skill.

## Regras ao escrever código de simulação

1. **Tempo injetado, nunca lido.** Nada de relógio de parede (`DateTime.Now`,
   `Stopwatch`, `Time.time`) dentro do tick. O tempo da simulação é
   `tick * dt` ou vem de uma abstração injetada (`TimeProvider`).
2. **Aleatoriedade com semente explícita.** Um gerador por domínio (combate,
   loot, IA), derivado da semente da simulação. Nunca `Random.Shared`, `new
   Random()` sem semente, `Guid.NewGuid()` ou `UnityEngine.Random` no tick.
   Derivar subsemente por entidade/evento evita que mudar a ordem de um sorteio
   altere todos os seguintes.
3. **Ordem estável.** Iterar `Dictionary`/`HashSet` não tem ordem garantida.
   Itere por chave ordenada, lista ou id crescente. Vale também para
   resultados de consulta espacial, filas de eventos e coleções concorrentes.
4. **Sem paralelismo com efeito no estado.** `Parallel.For`, `Task.WhenAll`,
   jobs que escrevem estado compartilhado: a ordem de término varia. Paralelize
   só cálculos puros e junte os resultados em ordem fixa.
5. **Ponto flutuante com cuidado.** O mesmo binário na mesma plataforma é
   determinístico; servidor .NET e cliente IL2CPP/Burst podem divergir em
   funções transcendentais (`sin`, `pow`), FMA e ordem de soma. Para regras
   que o cliente prevê, prefira inteiros, ponto fixo ou funções próprias
   testadas com vetores de referência nos dois lados.
6. **Entrada só pelo tick.** Input de jogador, mensagens e eventos externos
   entram enfileirados e são aplicados no início de um tick definido, nunca no
   meio, vindos de outra thread.
7. **Estado fora da simulação não decide nada.** Cache, métricas e logs podem
   observar; se um `if` depende deles, o resultado depende de quando rodou.

## Ao revisar um diff

Procure, nesta ordem: leitura de relógio, gerador sem semente, iteração de
coleção sem ordem, `async`/threads tocando estado, float em regra prevista
pelo cliente, alocação no hot path do tick (não quebra determinismo, mas
quebra o orçamento). Aponte `arquivo:linha` e o cenário concreto que diverge.

## Roteiro: depurar dessincronização

1. **Reproduza com a semente.** Fixe semente e entradas gravadas; rode duas
   vezes no mesmo processo e em dois processos. Se diverge no mesmo processo,
   é estado vazando entre execuções (estático, cache, pool).
2. **Ache o primeiro tick divergente.** Grave um hash do estado por tick
   (posições, vida, inventário, estado do RNG) nas duas execuções e compare.
   Bisseccione: o bug está no primeiro tick com hash diferente, não onde o
   sintoma apareceu.
3. **Ache o primeiro campo divergente** naquele tick, despejando o estado
   ordenado das duas execuções e fazendo diff.
4. **Classifique a causa** pela lista de regras acima; quase sempre é uma
   delas.
5. **Prenda num teste.** Semente + entrada mínima que reproduz, comparando o
   hash final. O teste entra antes da correção e passa depois.

Entre cliente e servidor o roteiro é o mesmo, com o hash por tick enviado
pelo cliente em modo de depuração e comparado com o do servidor.

## Testes que pegam o que revisão não pega

- **Fuzz por semente:** rode muitas sementes e entradas aleatórias contra a
  simulação e confira invariantes (hash igual em duas execuções, saldo que
  não surge do nada). Na falha, o relatório imprime a semente e o comando
  para repetir; ela vira teste fixo.
- **Concorrência sistemática:** para código que cruza thread da rede, fila e
  tick, uma ferramenta que explora as intercalações possíveis (no .NET,
  Coyote) acha corrida que um teste comum só vê uma vez em mil. Use onde o
  contrato é "só o tick toca o estado" e a fila é o único caminho.
- **Soak:** execução longa com bots, para vazamento, crescimento de memória
  e deriva de estado que só aparecem depois de milhares de ticks.
- Teste de simulação não usa relógio de parede nem `Thread.Sleep`: avance o
  tempo injetado.
