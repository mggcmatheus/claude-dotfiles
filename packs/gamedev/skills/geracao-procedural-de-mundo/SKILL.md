---
name: geracao-procedural-de-mundo
description: Planejar, alterar ou validar geradores offline de terreno, rios, vegetação, assentamentos e regiões jogáveis. Use quando uma mudança gerar ou regenerar mapas, cenas, dados espaciais ou outros artefatos de mundo; para o desenho da experiência do espaço, use design-de-niveis.
---

# Geração procedural de mundo

Um mundo gerado precisa ser reproduzível e respeitar as decisões autorais.
Descubra no projeto quais arquivos são entrada, quais são artefatos gerados e
quais ajustes foram feitos à mão. Não substitua trabalho manual por uma nova
geração sem identificar o que seria perdido.

## Antes de alterar o gerador

1. Trace a cadeia de dependências da entrada até a cena ou o build. Separe
   dados versionados, cache descartável e exportações consumidas pelo jogo.
2. Registre semente, versão do gerador, resolução, sistema de coordenadas e
   unidade de medida. Verifique se cliente e servidor leem a mesma geometria.
3. Identifique restrições locais: limites do mapa, declive transitável,
   continuidade de rios e estradas, costa, áreas protegidas e encaixe entre
   regiões. As regras e os números vêm do projeto, não desta skill.

## Ao mudar

- Altere primeiro a fonte do resultado. Refaça apenas os artefatos afetados,
  na ordem exigida pelas dependências do projeto.
- Preserve a reprodução pela mesma entrada e semente. Se houver sorteio,
  registre onde a semente entra e confira se a ordem das operações importa.
- Valide junções e bordas, não só o centro de cada região. Procure buracos,
  degraus, rios interrompidos, edifícios sobre água e caminhos sem acesso.
- Compare antes e depois com medidas adequadas ao caso, como área transitável,
  inclinação, quantidade de objetos e distância entre pontos de interesse.
  Inspecione também uma prévia visual quando a mudança afetar a cena.
- Confira quais exportações entram no controle de versão ou no LFS antes de
  adicioná-las. Não inclua cache ou saída temporária por hábito.

## Entrega

Informe entradas e sementes usadas, artefatos regenerados, verificações
numéricas e visuais e locais que ainda precisam de inspeção no editor. Para
topologia, navegação e ritmo do espaço, aplique também `design-de-niveis`;
para regras de simulação em tempo de execução, `simulacao-deterministica`.
