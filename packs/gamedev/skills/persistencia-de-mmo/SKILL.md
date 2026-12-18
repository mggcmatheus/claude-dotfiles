---
name: persistencia-de-mmo
description: Projetar, alterar ou investigar persistência de estado de jogo online, como inventário, carteira, personagem e eventos assíncronos. Use em mudanças de banco, cache, filas, migrações ou reconexão com risco de perda, duplicação ou reordenação de dados; não substitui revisão do tick ou do transporte de rede.
---

# Persistência de MMO

O jogador deve voltar a um estado durável e coerente mesmo após repetição de
mensagem, queda de processo ou reconexão. Use a arquitetura e as garantias
documentadas pelo projeto; não presuma que Redis, banco e memória compartilham
uma transação.

## Desenhe o caminho do estado

1. Identifique a autoridade de cada dado: simulação, banco, cache ou cliente.
   Marque onde a mudança nasce, quando é confirmada e de onde é recuperada.
2. Trace a passagem do tick para trabalho externo. I/O, retry e lock de banco
   não devem decidir o resultado de um tick já em andamento.
3. Defina a unidade atômica da mudança. Para itens e moeda, confira os dois
   lados de uma transferência e o registro que explica sua razão.
4. Diga qual identificador torna a operação idempotente. Um consumidor pode
   receber o mesmo evento de novo após gravar e antes de confirmar a fila.

## Falhas a testar

- Repetição, atraso e inversão de operações; duas sessões alterando o mesmo
  personagem; desconexão durante a gravação.
- Processo interrompido antes e depois do commit, da publicação e do ack.
- Cache ausente ou obsoleto e reconstrução a partir da fonte durável.
- Migração aplicada sobre dados existentes, inclusive valores nulos e versões
  antigas. Reversão só quando o projeto a permite e sem perda inadvertida.

Prefira invariantes observáveis: saldo e quantidade não surgem do nada,
operações confirmadas sobrevivem à reconexão e retry não duplica efeito.
Use testes de integração para fronteiras de banco e fila; mocks isolados não
comprovam essas garantias.

## Entrega

Explique a autoridade, o limite da transação, a estratégia de retry e a
recuperação. Registre as falhas exercitadas e qualquer janela ainda sem
garantia. Para ordem e tempo dentro do tick, aplique
`simulacao-deterministica`; para mensagens entre cliente e servidor,
`netcode-autoritativo` e `evolucao-de-protocolo` quando couber.
