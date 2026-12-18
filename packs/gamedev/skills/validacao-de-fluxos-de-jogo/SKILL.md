---
name: validacao-de-fluxos-de-jogo
description: Planejar e executar verificação de um fluxo jogável que atravessa duas ou mais partes do jogo, como login até entrar no mundo, combate, inventário ou reconexão. Use quando testes de uma camada não comprovam a experiência completa; não acione para uma alteração local já coberta por teste direcionado.
---

# Validação de fluxos de jogo

Um fluxo só está validado se as passagens entre suas partes funcionarem. Use
os comandos, ambientes e restrições de teste definidos pelo repositório; não
invente uma suíte paralela nem rode testes caros sem risco correspondente.

## Escolha a menor prova suficiente

1. Descreva o percurso do jogador e os limites cruzados: UI, cliente, rede,
   servidor, dados duráveis e retorno visual. Liste o resultado observável em
   cada passagem.
2. Escolha uma condição inicial controlável e um caso de falha relevante.
   Fixe semente, conta, conteúdo e versão quando isso afetar a reprodução.
3. Use testes de unidade para regras, integração para fronteiras reais e E2E
   para o percurso completo. Não trate um mock do servidor como prova de
   login, persistência ou transporte reais.
4. Confirme que a automação encontra elementos por identificadores estáveis
   quando o projeto os exige. Evite depender de posição, estilo ou texto que
   muda com localização.
5. Execute primeiro os testes afetados e amplie até a suíte completa apenas
   nos marcos e condições definidos pelo projeto.

## O que registrar

Informe ambiente, comandos, versões, resultado esperado e observado. Separe
falha do produto, falha da infraestrutura de teste e etapa não executada.
Captura ou vídeo comprova aparência e percurso visual, mas não substitui
assertivas de estado. Para desempenho, use `orcamento-de-desempenho`; para
reprodução de dessync, `simulacao-deterministica`.
