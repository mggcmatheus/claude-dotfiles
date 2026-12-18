---
name: orcamento-de-desempenho
description: Medir e defender o orçamento de desempenho de um jogo (ms por quadro no cliente, ms e alocação por tick no servidor, banda) antes de otimizar ou aprovar mudança. Use antes de otimizar, ao revisar código por quadro ou por tick, ao comparar antes e depois, e para FPS, stutter, GC e tick estourado.
---

# Orçamento de desempenho

Não otimize nem aprove "está mais lento" sem número. O orçamento vem de
regras do projeto (meta de quadro, taxa de tick, trava de piora por change),
que prevalecem sobre os exemplos desta skill.

## Os orçamentos

| Onde | Orçamento | De onde vem |
|---|---|---|
| Cliente | ms por quadro | 16,6 ms a 60 FPS, 33,3 ms a 30 FPS, no **nível de qualidade alvo** |
| Servidor | ms por tick | 33,3 ms a 30 Hz, mas mire em bem menos (picos, GC, mais jogadores) |
| Servidor | alocação por tick | Idealmente zero no hot path |
| Rede | bytes/s por jogador | Pior caso de visibilidade, não o médio |

## Método

1. **Defina o cenário reproduzível:** mesma cena, mesma câmera, mesma semente,
   mesmo número de entidades/bots, mesmo nível de qualidade.
2. **Meça antes** (linha de base), várias execuções; registre mediana e p95/
   p99, não só a média. Picos importam mais que a média em jogo.
3. **Mude uma coisa.**
4. **Meça depois** no mesmo cenário e compare com a linha de base.
5. **Registre** os números na change ou no PR.

## Ferramentas

**Cliente Unity**
- Profiler (CPU, GPU, Memory) conectado a um **build de desenvolvimento**,
  não ao editor: o editor distorce.
- Frame Timing / `FrameTimingManager` para CPU vs GPU por quadro.
- Systems window do Entities para custo por sistema.
- Frame Debugger para draw calls e passes do URP.

**Servidor .NET**
- `dotnet-counters` (CPU, GC, alocação por segundo, thread pool) com o
  servidor sob carga de bots.
- `dotnet-trace` + visualização (PerfView, speedscope) para achar o método
  quente.
- BenchmarkDotNet com `[MemoryDiagnoser]` para microbenchmark de uma
  função isolada (pathfinding, serialização, consulta espacial).
- Métricas do próprio servidor (histograma de tempo de tick) no Prometheus/
  Grafana, se o projeto tiver.

## Suspeitos comuns

- **Alocação no hot path:** LINQ, closures, `params`, boxing, `string`
  formatada para log desligado, `ToArray()`/`ToList()` por tick.
- **Complexidade escondida:** busca linear por entidade dentro de outro loop
  (O(n²) que só aparece com muitos jogadores).
- **Trabalho que não precisava rodar todo tick/quadro:** recalcular o que
  não mudou, IA longe de qualquer jogador.
- **Sincronização:** locks no caminho do tick, `async` que volta para a
  thread do tick.
- **GPU:** overdraw, sombras em luz demais, materiais não agrupados,
  pós-processamento caro no nível baixo.

## Ao revisar uma mudança

Pergunte: ela roda por quadro ou por tick? Por entidade? Aloca? O pior caso
(muitos jogadores, cidade cheia) foi considerado? Se o projeto tem trava de
piora por change, a mudança tem medição antes/depois que prove estar dentro
dela.

## Política por fase do projeto

O rigor da medição acompanha a decisão do projeto sobre quando ajustar:

- **Trava grosseira por change:** a change só é barrada por piora clara
  (por exemplo, mais de 2 ms de quadro ou o dobro do custo medido antes). O
  que passa dessa linha mas é menor não bloqueia: vai para a lista do passe
  final, com o número medido.
- **Passe de desempenho no fim:** o ajuste fino (frações de ms, poucos por
  cento de tick) se faz uma vez, num build, com tudo pronto, porque o que se
  ajusta cedo é refeito por mudanças seguintes e o editor não mede com essa
  precisão.
- Ao revisar, leia a regra do projeto antes de exigir p95 ou meta fina: se
  ele adota trava grosseira, cobre a trava e o registro do número, não a
  otimização.

Para saber se um trecho roda por quadro ou por tick, siga as chamadas até o
laço do tick ou o `OnUpdate` em vez de adivinhar.
