---
name: netcode-autoritativo
description: Netcode com servidor autoritativo para jogo em tempo real e MMO (predição, reconciliação, interpolação, compensação de latência, snapshot e delta, validação de input). Use ao desenhar, implementar ou revisar o que trafega entre cliente e servidor (movimento, combate, sessões, input), ou ao investigar lag, rubber band e trapaça.
---

# Netcode autoritativo

O servidor decide; o cliente pede e mostra. Toda escolha de netcode é uma
troca entre responsividade, justiça e custo de banda/CPU. As regras do
repositório e as specs do protocolo prevalecem sobre esta skill.

## Princípios

- **O cliente envia intenção, não resultado.** "Andar para frente com esta
  câmera no tick T", não "estou na posição X". "Usar golpe pesado mirando Y",
  não "acertei Z por 40". O servidor valida limites (velocidade, alcance,
  cooldown, recursos) e descarta o resto.
- **Tudo que chega do cliente é hostil.** Tamanhos, índices, ids de entidade,
  ticks e enums fora do intervalo encerram ou ignoram a mensagem sem afetar
  outras conexões.
- **Cada lado sabe em que tick está.** Input carrega o tick do cliente;
  snapshot carrega o tick do servidor. Sem isso não há reconciliação nem
  compensação.

## Técnicas e quando usar

| Técnica | Para quê | Custo |
|---|---|---|
| **Predição local** | O próprio personagem responde no quadro do input | Precisa rodar a mesma regra no cliente (código compartilhado, determinístico) |
| **Reconciliação** | Corrigir a predição quando o snapshot chega | Guardar inputs não confirmados e reaplicá-los sobre o estado do servidor |
| **Interpolação de entidades** | Outros jogadores e criaturas se movem suave | Mostra o passado (buffer de 100–150 ms) |
| **Extrapolação** | Esconder perda de pacote curta | Erra em mudança de direção; limite a poucos ticks |
| **Compensação de latência** | Acerto justo pelo que o atacante viu | Histórico de posições no servidor; abre margem para "levei golpe atrás da parede" |
| **Telegrafar ações** | Ataques de criatura legíveis apesar da latência | Exige design: o aviso vem antes do impacto |

Regra prática: preveja só o que o jogador controla diretamente; interpole o
resto; compense só onde a sensação de injustiça é maior que o custo.

## Snapshot e banda

- Mande **delta** contra o último snapshot confirmado, não estado completo.
- **Relevância por distância/interesse:** perto em todo tick, longe a cada N
  ticks, fora do alcance nada.
- **Quantize** posições e ângulos para a precisão que a tela precisa.
- Calcule o orçamento: bytes por entidade × entidades visíveis × taxa de
  envio. Meça no pior caso (cidade cheia, combate em grupo), não no médio.
- Mensagens confiáveis e ordenadas só para o que não pode perder (inventário,
  chat, transações). Estado contínuo vai no canal que tolera perda, porque o
  próximo snapshot o substitui.

## Diagnóstico rápido

| Sintoma | Causa provável |
|---|---|
| Personagem volta para trás ("rubber band") | Predição diverge da regra do servidor, ou validação de velocidade rígida demais |
| Outros jogadores teleportam | Buffer de interpolação pequeno para o jitter, ou snapshot perdido sem extrapolação |
| "Acertei na tela e não contou" | Falta compensação de latência ou o acerto usa estado do presente |
| "Levei golpe que já tinha desviado" | Defesa avaliada no tick do servidor, não no tick que o jogador via |
| Banda cresce com jogadores ao quadrado | Sem filtro de relevância |

## Ao revisar

Confira: o servidor valida cada campo de input; a regra prevista é a mesma
nos dois lados; nada no cliente decide resultado; mensagens novas têm limite
de tamanho; o custo de banda do recurso novo foi estimado no pior caso.
