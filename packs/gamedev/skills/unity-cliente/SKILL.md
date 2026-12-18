---
name: unity-cliente
description: Boas práticas para o código de cliente Unity fora do ECS - MonoBehaviour, ciclo de vida, alocação em Update, pooling, UI (uGUI e UI Toolkit), Terrain, Animator, Input System, cenas e prefabs. Use ao escrever, alterar ou revisar MonoBehaviour, UI, câmera, animação ou ligação do cliente com a rede; para ISystem, Baker e Burst, use unity-dots.
---

# Unity: cliente com GameObjects

Em muitos clientes a maior parte do código é `MonoBehaviour`, e o ECS cuida
só de uma parte da simulação. Antes de afirmar uma API, confira a versão do
Unity (`ProjectSettings/ProjectVersion.txt`) e dos pacotes
(`Packages/manifest.json`); o que vale para uma versão pode estar obsoleto
em outra. As regras do repositório prevalecem sobre esta skill.

## Ciclo de vida

- `Awake` para referências próprias e estado inicial; `OnEnable`/`OnDisable`
  para assinar e cancelar eventos, em par; `Start` para o que depende de
  outros objetos já inicializados. Quem assina em `OnEnable` cancela em
  `OnDisable`; assinatura esquecida mantém objeto morto vivo e chama método
  de objeto destruído.
- Não dependa da ordem de `Awake` entre objetos. Se a ordem importa, torne a
  dependência explícita (referência serializada, inicialização chamada por
  quem manda) em vez de `Script Execution Order`.
- Teste de objeto destruído (`obj == null` do Unity) vale para `UnityEngine.
  Object`; `?.` e `??` ignoram essa sobrecarga e deixam passar referência
  destruída.

## Update sem alocação

`Update`, `LateUpdate` e `FixedUpdate` rodam todo quadro; qualquer
alocação vira pico de GC.

- Nada de `GetComponent`, `Find*`, LINQ, `string` concatenada ou formatada,
  boxing, closure ou `new` de coleção dentro deles. Guarde a referência em
  `Awake`; troque texto por contador ou atualize só quando o valor mudar.
- Consulta de física e de animação com variante sem alocação (buffer
  reaproveitado, `Animator.StringToHash` guardado em campo).
- Instancie e destrua em quantidade só com pool (`UnityEngine.Pool`); ative e
  desative em vez de destruir o que volta logo.
- Corrotina aloca a cada `StartCoroutine` e a cada `new WaitForSeconds`;
  guarde o `Wait*` em campo ou use `Awaitable` quando a versão tiver.
- Campo de dado que a regra lê de vários lugares vai em `ScriptableObject`
  ou serviço explícito, não em `static` mutável (sobrevive entre execuções
  do editor com domain reload desligado).

## Threads e rede

A API do Unity só roda na thread principal. Callback de socket ou de
biblioteca de rede que chega em outra thread enfileira a mensagem, e um
`Update` a consome. Estado de jogo recebido da rede só é aplicado nesse
ponto; quem aplica não bloqueia esperando o servidor.

## Interface

- **uGUI:** separe em `Canvas` o que muda todo quadro do que é estático (uma
  mudança suja o canvas inteiro); desligue `Raycast Target` no que não
  recebe clique; evite `Layout Group` aninhado em lista longa.
- **UI Toolkit:** estilo em USS, estrutura em UXML, lógica em C#; consulte
  elementos uma vez e guarde a referência; não recrie a árvore a cada
  atualização, altere o que mudou.
- Texto e valor que vêm de dado vão para a tela por um ponto só, para a
  mesma regra de formatação valer em todo lugar.
- Identificadores estáveis nos elementos que a automação de teste usa
  (`name` ou `data-testid`, conforme a convenção do projeto).

## Animator, Terrain e câmera

- `Animator`: parâmetros por hash, transições com condição explícita, e
  evento de animação só para sincronizar efeito, não para decidir regra.
- Terrain: custo de detalhe, árvore e distância de desenho muda por nível de
  qualidade; confirme o nível alvo antes de medir.
- Câmera e input: um dono para a câmera principal; leia input pelo Input
  System (ação e callback), não por polling espalhado.

## Cenas e prefabs

- Mudança em cena ou prefab é diff de YAML: feita pelo editor, não à mão.
  Se precisar editar texto, mexa só no campo, nunca no `guid` nem no
  `fileID`, e confira que o `.meta` foi junto no commit.
- Prefab com variante para o que muda por uso; não copie o prefab.
- Referência por `[SerializeField]` (ou `AssetReference`, se o projeto usa
  Addressables), não por `Resources.Load` nem por nome em `string`.

## Ao revisar

Confira: assinatura sem cancelamento, alocação em `Update`, referência
destruída tratada com `?.`, API de Unity fora da thread principal, canvas
sujo por quadro, `Find*` ou `GetComponent` em laço, API obsoleta na versão
do projeto, e se o resultado visual foi visto, não só o teste passou.

## Desempenho

Meça com o Profiler num build de desenvolvimento (veja
`orcamento-de-desempenho`); o editor distorce. Suspeitos nesta ordem: GC em
`Update`, canvas sujo, draw calls por material não compartilhado, custo de
Terrain e de partículas no nível de qualidade alvo.
