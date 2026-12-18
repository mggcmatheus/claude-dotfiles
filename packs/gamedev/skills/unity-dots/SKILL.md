---
name: unity-dots
description: Boas práticas de Unity 6 com DOTS (Entities/ECS, Burst, Jobs, baking) e IL2CPP. Use ao escrever, alterar ou revisar ISystem, SystemBase, IComponentData, Baker ou IJobEntity, e ao investigar "funciona no editor e não no build". Para MonoBehaviour e UI, use unity-cliente.
---

# Unity DOTS

Antes de afirmar uma API, confira a versão dos pacotes no
`Packages/manifest.json`: Entities e URP mudam entre versões, e o que vale
para Entities 1.x pode não valer para a versão do projeto. Quando houver
dúvida, procure a documentação da versão instalada em vez de confiar na
memória. As regras do repositório prevalecem sobre esta skill.

## Estrutura

- **`ISystem` (struct) por padrão**, compatível com Burst. `SystemBase` só
  quando precisar de código gerenciado (UI, `GameObject`, serviços).
- **Componentes `IComponentData` só com dados blittable.** Referência
  gerenciada (`class`, `string`, `List<T>`) num componente tira do Burst e dos
  chunks; use `FixedString`, `DynamicBuffer`, `BlobAssetReference` ou um
  componente gerenciado consciente.
- **Bakers** convertem autoria em dados de runtime. Nada de lógica de jogo no
  baker; ele roda no editor e no build de subcena.
- Declare a ordem com `[UpdateInGroup]`, `[UpdateBefore]` e `[UpdateAfter]`.
  Depender da ordem implícita gera bug que aparece só depois de criar outro
  sistema.

## Mudanças estruturais

Criar/destruir entidade e adicionar/remover componente movem dados entre
chunks e invalidam iteração em andamento.

- Dentro de loop ou job: use `EntityCommandBuffer` (do sistema de ECB do
  grupo certo) e reproduza depois.
- Liga/desliga frequente: prefira `IEnableableComponent` a adicionar/remover.
- Muitas mudanças por quadro custam caro mesmo com ECB; agrupe.

## Burst e Jobs

- `[BurstCompile]` no sistema e no job; sem `try/catch`, sem gerenciado, sem
  `static` mutável.
- `IJobEntity`/`IJobChunk` com `ScheduleParallel` quando o trabalho é por
  entidade e sem escrita compartilhada. Escrita em entidade de outra pede
  `ComponentLookup` com o cuidado de não haver duas escritas no mesmo
  alvo.
- Não chame `.Complete()` no meio do quadro sem necessidade: perde o
  paralelismo e esconde dependência mal declarada.
- Matemática com `Unity.Mathematics` (`float3`, `math.*`), não `Vector3`/
  `Mathf`, dentro de código Burst.

## IL2CPP e build

- Código chamado só por reflexão (serialização, DI) pode ser removido pelo
  stripping; use `[Preserve]` ou `link.xml`.
- Genéricos com tipos só conhecidos em runtime podem faltar no AOT.
- Ponto flutuante e ordem de operações podem diferir entre Mono no editor e
  IL2CPP/Burst no build: regra compartilhada com o servidor precisa de
  vetores de referência testados no build, não só no editor.
- Teste de comportamento que importa roda também no build, não só no
  EditMode.

## Desempenho do cliente

Meça com o Profiler e o Entities Hierarchy/Systems window antes de otimizar
(veja a skill `orcamento-de-desempenho`). Suspeitos comuns: sistema rodando
sem filtro de mudança, query que pega chunks demais, `structural change` por
quadro, alocação gerenciada (GC) em `SystemBase`, draw calls por material
não compartilhado.

## Ao revisar

Confira: componente gerenciado sem motivo, structural change dentro de loop,
ordem de sistema implícita, `Complete()` desnecessário, API conferida contra a
versão do pacote, e se a mudança foi testada também em build IL2CPP quando
toca regra compartilhada.

Código de cliente que não é ECS (`MonoBehaviour`, UI, Terrain, Animator)
fica com a skill `unity-cliente`.
