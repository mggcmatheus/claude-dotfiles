---
name: observabilidade-de-mmo
description: Instrumentar ou investigar comportamento de serviços de jogo online com logs, métricas e rastros. Use para incidentes, erros intermitentes, alertas e diagnóstico que cruza login, sessão, shard, tick ou persistência; profiling de FPS e otimização pertencem a orcamento-de-desempenho.
---

# Observabilidade de MMO

Uma medição deve ajudar a responder o que aconteceu com uma sessão ou com o
mundo sem expor dados sensíveis nem sobrecarregar o caminho do tick. Aproveite
o padrão de telemetria e os identificadores já usados pelo projeto.

## Instrumentar

1. Comece com a pergunta operacional: qual falha precisa ser distinguida de
   qual outra? Escolha sinal, unidade e ponto de coleta a partir dela.
2. Relacione eventos entre login, sessão, shard, tick e gravação com ids de
   correlação estáveis. Não use nome, e-mail, segredo ou payload privado como
   rótulo de métrica ou campo de log sem necessidade autorizada.
3. Para métricas, defina denominador, janela e cardinalidade. Id de jogador
   ou sessão como label costuma tornar uma série impraticável; use logs ou
   rastros para investigar um caso individual.
4. Colete contadores de falha e latências no limite relevante. Um erro de
   gravação precisa aparecer como erro de persistência, não só como atraso
   genérico do tick.
5. Mantenha o custo previsível: agregação, amostragem ou emissão fora do
   caminho crítico quando o volume por entidade for alto.

## Investigar um incidente

Delimite período e impacto; siga uma sessão afetada e uma saudável pelos
mesmos pontos; localize a primeira divergência; confronte logs com métricas
e estado durável. Registre hipótese e evidência antes de mudar código ou
configuração. Verifique se o sinal proposto teria detectado a falha sem
gerar alerta permanente.

## Entrega

Indique nomes e unidades dos sinais, campos de correlação, limites de
cardinalidade, consultas ou painéis usados e lacunas restantes. Para medir
custo e otimizar, aplique `orcamento-de-desempenho`.
