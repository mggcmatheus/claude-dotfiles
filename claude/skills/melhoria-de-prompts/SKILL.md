---
name: melhoria-de-prompts
description: >
  Ajuda a diagnosticar e reescrever prompts para o Claude (ou outros modelos de IA)
  para torná-los mais claros, específicos e eficazes. Use esta skill sempre que o
  usuário pedir para melhorar, revisar, otimizar, reescrever ou dar feedback sobre
  um prompt, instrução de sistema, ou texto que será usado para instruir uma IA —
  mesmo que ele não use a palavra "prompt" explicitamente (por exemplo: "esse texto
  que uso pra pedir resumos não está funcionando bem", ou "quero que a IA sempre
  responda nesse formato, como escrevo isso?"). Também use quando o usuário pedir
  ajuda para criar um prompt do zero para uma tarefa específica.
---

# Melhoria de Prompts

Esta skill ajuda a transformar prompts vagos, confusos ou ineficazes em prompts claros, específicos e bem estruturados — tanto revisando prompts existentes quanto ajudando a criar novos do zero.

## Processo

Ao receber um prompt para melhorar (ou um pedido para criar um), siga estas etapas:

### 1. Entenda o objetivo antes de reescrever

Antes de editar, identifique (perguntando ao usuário se não estiver claro):
- **Qual tarefa** o prompt deve realizar
- **Quem/o que vai executá-lo** (Claude no chat, uma API, um agente automatizado) — isso muda quanto contexto é necessário
- **Que resultado "bom"** parece — formato, tom, tamanho, nível de detalhe esperado
- Se há **exemplos de saídas boas ou ruins** que já foram geradas com o prompt atual

Não pule direto para a reescrita se o objetivo não estiver claro — um prompt "melhorado" sem entender o objetivo real costuma só ficar mais bonito, não mais eficaz.

### 2. Diagnostique o prompt atual (se houver um)

Avalie contra este checklist e aponte especificamente o que falta:

| Critério | Pergunta a fazer |
|---|---|
| **Clareza da tarefa** | Fica óbvio, numa leitura, o que a IA deve fazer? |
| **Contexto suficiente** | A IA tem a informação de fundo necessária (público-alvo, situação, restrições do negócio)? |
| **Especificidade** | Há ambiguidade que permite múltiplas interpretações razoavelmente diferentes? |
| **Formato de saída** | Está definido como a resposta deve ser estruturada (lista, tabela, tamanho, tom)? |
| **Exemplos** | Para tarefas com um "estilo certo", há exemplo(s) do output desejado (few-shot)? |
| **Casos de borda** | O prompt diz o que fazer quando falta informação, ou em situações ambíguas? |
| **Passo a passo** | Para tarefas complexas/multi-etapa, o prompt pede raciocínio explícito antes da resposta final? |
| **Negativos úteis** | Quando relevante, o prompt diz o que evitar, não só o que fazer? |

Não aponte todos os itens sempre — foque nos 2-4 problemas que mais explicam por que o prompt atual não funciona bem.

### 3. Reescreva

Ao reescrever, aplique estas técnicas conforme o caso (não é necessário usar todas):

- **Seja direto e específico**: troque instruções genéricas ("escreva um bom resumo") por instruções concretas ("resuma em 3 bullets, cada um com no máximo 20 palavras, focando em decisões tomadas, não em discussão").
- **Separe contexto de instrução**: contexto/dados de um lado, a tarefa pedida claramente destacada do outro (blocos, tags XML como `<contexto>`/`<tarefa>`, ou seções com título funcionam bem).
- **Use exemplos (few-shot)** quando o "tom certo" é mais fácil de mostrar do que descrever.
- **Peça raciocínio antes da resposta** em tarefas que envolvem análise, decisão ou múltiplos passos ("pense passo a passo antes de responder", ou peça uma seção de raciocínio separada da resposta final).
- **Defina o formato de saída explicitamente**: estrutura, tamanho, se deve incluir explicações ou só o resultado, tags específicas a usar.
- **Adicione restrições e negativos quando relevante**: o que não fazer, o que evitar, limites de escopo.
- **Evite ambiguidade de escopo**: se o prompt permite interpretações muito diferentes da tarefa, feche essa brecha.

### 4. Entregue o resultado

Sempre mostre:
1. **O prompt reescrito** (em bloco de código, pronto para copiar/usar)
2. **Um resumo curto das mudanças principais** e por que cada uma ajuda — não uma lista exaustiva, só os 2-4 pontos que mais importam
3. Se fizer sentido, **uma pergunta de acompanhamento** oferecendo ajustar tom, tamanho, ou testar com um exemplo real

Não é necessário reescrever o prompt inteiro do zero se pequenos ajustes já resolvem — prefira a menor mudança que resolve o problema real, mantendo a voz e intenção original do usuário.

## Exemplo rápido

**Prompt original:**
> "Escreva um email para o cliente sobre o atraso."

**Diagnóstico:** falta contexto (qual atraso, para quem, qual é a relação com o cliente), tom não definido, tamanho não definido, não diz o que incluir (novo prazo? desculpa? próximos passos?).

**Prompt melhorado:**
> "Escreva um e-mail para o cliente [nome/empresa] avisando sobre um atraso de [X dias] na entrega de [projeto/produto]. Tom: profissional, mas caloroso — reconheça o incômodo sem ser excessivamente formal. Inclua: (1) o motivo do atraso em uma frase, sem entrar em detalhes técnicos internos, (2) a nova data prevista, (3) o que estamos fazendo para evitar que se repita. Máximo de 150 palavras. Não prometa nada que não foi confirmado pela equipe de operações."

## Quando o usuário pede um prompt novo (não uma revisão)

Siga o mesmo processo, mas comece pela etapa 1 (entender o objetivo) com mais perguntas, já que não há um rascunho para diagnosticar. Depois vá direto para a etapa 3 (escrever) usando as mesmas técnicas.
