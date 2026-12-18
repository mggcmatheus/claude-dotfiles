---
name: evolucao-de-protocolo
description: Evoluir contratos Protobuf sem quebrar cliente e servidor em versões diferentes (números de campo, reserved, enum, oneof, buf lint e buf breaking). Use ao criar, alterar ou revisar arquivo .proto, mensagem, campo ou enum do protocolo, ou código gerado dele.
---

# Evolução de protocolo (Protobuf)

Cliente antigo e servidor novo convivem, ao menos durante uma atualização. O
contrato evolui de forma aditiva; o que não é aditivo é decisão explícita, com
versão. As regras do repositório (lint do Buf, spec do protocolo, código
gerado commitado) prevalecem sobre esta skill.

## Sempre seguro

- Campo novo com **número nunca usado** antes.
- Mensagem nova; valor novo de enum **no fim**; caso novo num `oneof` (o
  receptor antigo vê "nenhum caso conhecido" e precisa tratar).
- Comentários e documentação.

## Nunca faça

- **Reusar número de campo**, nem de campo removido. Remova com
  `reserved 7;` e `reserved "nome_antigo";`.
- Mudar o **tipo** de um campo (mesmo `int32`→`int64` muda a semântica em JSON
  e em negativos).
- Mover campo existente para dentro ou fora de um `oneof`.
- Renomear campo ou enum quando houver serialização JSON (o `buf breaking`
  com `WIRE_JSON` acusa).
- Mudar o significado de um valor sem mudar o nome ou o número: compila, passa
  no `buf breaking` e quebra o jogo.

## Enums

- O primeiro valor é `X_UNSPECIFIED = 0`, nunca um significado real: é o que
  chega quando o campo não veio.
- O receptor **precisa** tratar valor desconhecido (vindo de versão mais
  nova): ignorar, cair no padrão ou rejeitar a mensagem, conforme a spec, mas
  nunca quebrar.

## Semântica e presença

- Em `proto3`, escalar ausente é igual a zero. Se "não enviado" e "zero" são
  coisas diferentes (ex.: tick 0, dano 0), use `optional` ou um wrapper.
- Limite tamanhos (`repeated`, `bytes`, `string`) na validação do receptor;
  o Protobuf não limita.

## Quando subir a versão do protocolo

Suba quando o receptor antigo **interpretaria errado** e não apenas ignoraria:
mudança de semântica, remoção de algo que ele exige, novo fluxo obrigatório
no handshake. Registre a decisão onde o projeto guarda (spec, ADR, changelog)
e garanta que a negociação de versão recusa a combinação incompatível com
mensagem clara.

## Ao alterar um .proto

1. Rode o lint e o breaking do projeto (`buf lint`, `buf breaking` contra a
   main).
2. Regenere o código e commite o gerado, se o projeto commitar.
3. Liste os consumidores da mensagem (servidor, cliente, painéis, bots) e
   confira cada um, inclusive o tratamento de valor desconhecido. No C#
   gerado, as referências do LSP sobre a classe ou o campo acham os usos sem
   pegar nomes iguais de outras mensagens.
4. Se a falha do `buf breaking` for intencional, não a contorne: explique na
   proposta por que é aceitável e como a versão protege.
