---
name: pipeline-de-assets
description: Integrar ou atualizar assets visuais e sonoros de jogo, da fonte até o uso no editor e no build. Use para modelos, animações, texturas, áudio, ícones e pacotes comprados quando importação, licença, escala, metadados ou versionamento precisarem de cuidado; shaders e custo de GPU ficam com renderizacao-e-gpu.
---

# Pipeline de assets

Um arquivo importado só está pronto quando a cena ou o build o consome com
escala, aparência e direitos de uso corretos. Siga a bíblia visual, os limites
de plataforma e as regras de versionamento do projeto.

## Da origem ao jogo

1. Registre origem, versão, licença e restrições de redistribuição. Separe o
   original, o arquivo de trabalho e o export final quando o projeto fizer
   essa distinção. Não publique um pacote comprado inteiro sem verificar a
   licença e a política do repositório.
2. Confira unidades, orientação, pivô e escala contra objetos existentes.
   Para personagens e animações, confira esqueleto, retargeting e poses de
   repouso antes de ligar ao controlador.
3. Revise geometria e materiais: normais, UV, transparência, texturas,
   compressão, mipmaps, colisores e variantes de qualidade relevantes.
   Defina LOD ou impostor quando distância e orçamento justificarem.
4. Preserve identificadores e metadados do editor. Mover um asset por fora
   do editor pode quebrar referências; confira as dependências antes de
   substituir ou apagar arquivos.
5. Verifique o destino no Git e no LFS. Inclua apenas fontes e exportações
   necessárias para reconstruir ou usar o asset.

## Validação

Abra o asset no contexto real: cena, iluminação, câmera, animação e plataforma
alvo. Um preview isolado não comprova a aparência no jogo. Quando houver
limite de desempenho, meça custo de memória, draw calls ou áudio em um cenário
reproduzível. Informe o que foi visto no editor e no build separadamente.

Para técnica de shader, iluminação e GPU, aplique `renderizacao-e-gpu`;
para orçamento e comparação antes/depois, `orcamento-de-desempenho`.
