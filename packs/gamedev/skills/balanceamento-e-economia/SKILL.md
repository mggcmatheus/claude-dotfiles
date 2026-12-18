---
name: balanceamento-e-economia
description: Propor e avaliar mecânicas, progressão, combate, crafting e economia de jogo com números (fontes e sumidouros, curvas, exploits). Use ao criar ou revisar regra de jogo, tabela de valores, drop, preço, XP, dano, cooldown ou receita; ou quando pedirem "balanceia", "forte demais", "inflação", "drop rate".
---

# Balanceamento e economia

Design de jogo se defende com objetivo de experiência e número. Os
documentos de design e as tabelas do projeto prevalecem sobre os exemplos
desta skill; o que não estiver aprovado lá é proposta.

## Antes de propor

1. **Objetivo de experiência:** o que o jogador deve sentir ou decidir
   (tensão, maestria, escolha de build, colaboração). Sem isso, não há como
   dizer se o número está certo.
2. **Loops:** momento a momento (segundos), sessão (minutos), longo prazo
   (dias). Diga em qual loop a mudança age e o que ela muda nos outros.
3. **Valores atuais:** leia as tabelas e o código das regras; balanceie a
   partir do que existe, não do zero.

## Números

- Toda proposta numérica vem com **premissas** (sessão média, jogadores por
  grupo, tempo por encontro) e a conta que leva ao resultado.
- Meça em unidades de experiência: tempo até matar (TTK), tempo até o
  próximo nível, encontros por item, horas até o objetivo.
- **Curvas:** linear para o que deve ser previsível; exponencial com teto
  para progressão longa; retorno decrescente para empilhamento de atributo.
- **Extremos:** confira o novato, o jogador médio e o hardcore/otimizador.
  Combinação de bônus que multiplica (e não soma) é o lugar clássico de
  degeneração.

## Economia

- Liste **fontes** (drop, missão, venda a NPC) e **sumidouros** (reparo,
  taxa, consumível, crafting que destrói insumo). Fonte sem sumidouro
  correspondente gera inflação.
- Estime o fluxo por jogador por hora nos dois lados e o saldo de longo
  prazo.
- Em multiplayer, toda transação é **autoritativa no servidor** e atômica;
  sinalize risco de duplicação (corrida, reconexão, rollback de save),
  overflow e troca entre contas.
- Item raro: diga a raridade alvo (quantos existem por mil jogadores) e
  como a taxa de drop chega nela.

## Riscos a apontar sempre

- Estratégia dominante que torna as outras escolhas irrelevantes.
- Farm automatizável (bot) com retorno maior que jogar normalmente.
- Mudança que invalida o progresso já feito pelos jogadores.
- Regra que só se valida jogando: proponha o teste de jogo ou a métrica
  de telemetria que mostra se funcionou.
