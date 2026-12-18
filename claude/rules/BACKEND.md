# Backend

Complementa as "Engineering Standards" do `CLAUDE.md`. Se o repositório
tiver regra própria no `CLAUDE.md` ou `AGENTS.md`, ela prevalece.

## Erros e validação

- Valide a entrada na borda (endpoint, handler, mensagem de rede). Dentro do
  domínio, confie no que já foi validado.
- Falha esperada de negócio segue o padrão do projeto (resultado tipado,
  erro de domínio). Exceção fica para o que é excepcional.
- Não capture exceção genérica sem tratar. Se capturar para logar, relance
  ou trate de verdade.
- Erro devolvido ao cliente não expõe stack, SQL, caminho interno nem
  segredo.

## Logs

- Log estruturado (campos nomeados, não string concatenada), no nível
  certo.
- Nunca registre senha, token nem dado pessoal completo.

## Dados

- Mudança de esquema só por migration. Nunca edite uma migration que já foi
  aplicada: crie outra.
- Remoção de coluna ou tabela em etapas: primeiro o código para de usar,
  depois uma migration remove.
- Consultas sempre parametrizadas, nunca SQL montado com entrada.
- Cuidado com N+1 e com consulta sem limite em listagem.

## Contratos

- Não quebre um contrato público (endpoint, mensagem de rede, evento,
  formato salvo em disco ou banco) sem pedido. Se precisar quebrar, explique
  o impacto e versione.
- Dado persistido continua legível depois da mudança: inclua a conversão do
  formato antigo ou uma migration.

## Concorrência e tempo

- Async de ponta a ponta. Nada de `.Result`, `.Wait()` ou bloqueio síncrono
  em código async, e propague o `CancellationToken` (ou o equivalente da
  linguagem).
- Datas em UTC no armazenamento e na rede. Converta só na exibição.
- Relógio e aleatório entram por injeção (`TimeProvider`, gerador com
  semente) na lógica que precisa ser testada ou determinística, nunca
  `DateTime.UtcNow` ou `Random` direto.

## Configuração

- Configuração e segredos vêm de variável de ambiente ou de arquivo de
  configuração, nunca do código.
