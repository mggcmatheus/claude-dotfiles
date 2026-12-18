---
name: design-de-niveis
description: Propor e avaliar espaços jogáveis (topologia, navegação, legibilidade, ritmo, encontros, pontos de interesse, escala). Use ao desenhar ou revisar mapa, região, dungeon, cidade, arena, spawn ou distribuição de encontros; ou quando "o jogador se perde" ou a área está vazia.
---

# Design de níveis

O espaço conduz o jogador sem texto. Mapas, documentos de nível, dados de
spawn e as regras de movimento e câmera do projeto prevalecem sobre esta
skill.

## Antes de propor

- **Experiência pretendida** do espaço (descoberta, tensão, respiro,
  social, combate) e o **caminho crítico** do jogador por ele.
- **Métricas do personagem:** velocidade, altura de pulo, alcance de visão
  e de ataque, raio de interação. Escala sem essas métricas é chute; cite os
  valores usados.

## Topologia

- Descreva o espaço como **grafo**: nós (áreas) e ligações (caminhos, portas,
  atalhos). Laços evitam voltar pelo mesmo caminho; atalhos que se abrem
  depois recompensam a exploração.
- **Gargalos** concentram encontros e controlam ritmo; em multiplayer
  competitivo, viram ponto de campe. Diga quando é intencional.
- Becos sem saída precisam de recompensa ou não deveriam existir.

## Navegação e legibilidade

- **Marcos** visíveis de longe orientam; repetição de módulos sem marco
  desorienta.
- Linha de visão revela o objetivo antes do caminho até ele.
- Luz, cor e forma indicam o caminho principal; o secundário é sugerido,
  não escondido.

## Ritmo e encontros

- Alterne tensão e respiro; após um pico, um lugar seguro.
- Encontros com intenção: o espaço oferece cobertura, flanco, altura ou
  rota de fuga coerentes com as mecânicas.
- Distribua recompensas e pontos de interesse para que, de qualquer ponto,
  algo novo esteja à vista ou a pouca distância (densidade em tempo de
  deslocamento, não em metros).

## Restrições técnicas

Considere streaming e limites de carregamento, densidade de entidades,
navmesh e IA, oclusão e custo de renderização, e, em multiplayer, área de
interesse da rede e pontos de concentração de jogadores.

## Entrega

Diagrama em texto (grafo em lista ou ASCII), o fluxo do jogador descrito
passo a passo e os riscos (onde pode se perder, onde pode travar, onde pode
explorar a geometria).
