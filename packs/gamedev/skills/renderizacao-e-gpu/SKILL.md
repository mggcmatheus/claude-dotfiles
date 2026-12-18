---
name: renderizacao-e-gpu
description: Shaders, materiais, iluminação, pós-processamento e VFX com foco em custo de GPU (variantes, overdraw, draw calls, batching). Use ao escrever ou revisar shader, Shader Graph, VFX, material, luz ou pipeline (URP, HDRP, Godot), ou ao investigar gargalo de GPU, material rosa ou preto no build.
---

# Renderização e GPU

O pipeline, a versão da engine e as plataformas alvo do projeto prevalecem
sobre esta skill. Confira APIs, macros e includes contra a versão em uso.

## Variantes e keywords

- Cada keyword multiplica variantes; build e memória crescem
  combinatoriamente. Prefira `shader_feature` (só o usado no build) a
  `multi_compile` quando a escolha é por material.
- Diga quantas variantes a mudança cria. Keyword local antes de global.
- Shader que fica rosa ou preto só no build: variante removida pelo
  stripping, include ausente ou recurso sem suporte na plataforma.

## Custo de GPU

| Fonte | Sinal | Mitigação |
|---|---|---|
| Overdraw / fill rate | transparências e partículas grandes empilhadas | menos camadas, recorte de geometria, resolução menor para efeitos |
| Fragment caro | muitas amostras de textura, ramos, precisão alta | `half` onde basta, mover cálculo para o vértice, LUT |
| Draw calls | muitos materiais e objetos | SRP Batcher (mesmo shader, CBUFFER compatível), GPU instancing, atlas |
| Sombras | luzes com sombra, cascatas, distância | menos luzes com sombra, distância e cascatas por nível de qualidade |
| Banda de memória | texturas sem compressão ou sem mipmap | formato comprimido da plataforma, mipmaps, streaming |
| Pós-processamento | efeitos em tela cheia no nível baixo | desligar ou reduzir por nível de qualidade |

## Iluminação

Baked para o estático, realtime só para o que se move ou muda. Light probes
e reflection probes para dinâmicos em cena baked. Defina o orçamento de
luzes por pixel por objeto e respeite-o.

## Validação

- Medição de GPU no hardware alvo e no nível de qualidade alvo, com Frame
  Debugger, RenderDoc ou o profiler de GPU da plataforma; o editor engana.
- Resultado visual só se afirma vendo: o que não pôde ser visto vai como
  pendência, com o que olhar (ângulo, luz, plataforma).
- Compatibilidade: confirme o comportamento nos backends gráficos que o
  projeto suporta (Vulkan, DX, Metal, GLES).
