# Design

## Context

- Hoje a conta é escolhida em `base::claude_dir(home)`, que lê o
  `CLAUDE_CONFIG_DIR` do processo do app ou cai em `~/.claude`. Aberto pelo
  menu, o app sempre usa `~/.claude`.
- `base::aplicar_base(dotfiles, claude_dir, agora)` e `base::estado_links` /
  `diff_settings` já recebem a pasta como parâmetro. A base não precisa mudar,
  só ser chamada com a pasta do perfil.
- `packs.rs` chama a CLI (`claude plugin ...`) por `rodar()`, que herda o
  ambiente do app, e lê `installed_plugins.json` e `settings.json` em
  `claude_dir(home)`.
- A ativação no escopo local fica em `<projeto>/.claude/settings.local.json`,
  que é do projeto e vale para qualquer perfil. Já a instalação (o cache, o
  `installed_plugins.json` e o `known_marketplaces.json`) é de cada perfil.
  É esse descompasso que as specs de `packs-por-perfil` tratam.
- `conferir_ativacao(projeto, id, ativo)` já corrige o `settings.local.json`
  depois da CLI (contorno de bug do Claude Code 2.1.314) e é reaproveitada
  aqui.
- O `.claude.json` com o `oauthAccount` fica em `~/.claude.json` no perfil
  padrão e em `<pasta>/.claude.json` nos perfis com `CLAUDE_CONFIG_DIR`.

## Goals / Non-Goals

**Goals:**
- Um único ponto que transforma o nome de perfil vindo da interface numa pasta
  confiável. Nenhum caminho vem da interface.
- Toda chamada à CLI de plugins com o ambiente certo, inclusive no perfil
  `claude` quando o app herdou outro `CLAUDE_CONFIG_DIR`.
- Reaproveitar a base e o contorno de ativação existentes, sem duplicar
  lógica.

**Non-Goals:**
- Apagar ou renomear perfis: são operações destrutivas e ficam fora; o usuário
  faz à mão.
- Status line por perfil: depois de criar um perfil, o usuário roda
  `/claude-hud:setup` nele. O app só mostra essa dica.
- Skills de terceiros (`skills-terceiros.json`, tela Máquina) por perfil: a
  Máquina continua checando o perfil padrão.
- Escrever o alias no shell (decisão do usuário: só mostrar e copiar).
- Persistir o perfil selecionado entre aberturas do app.

## Decisions

### D1. Perfil identificado pelo nome do comando, descoberto pelo disco
O nome do perfil é o do comando (`claude`, `claude-1`) e a pasta é sempre
`home/.<nome>`. A lista vem de ler a home: `.claude` mais cada pasta
`.claude-<sufixo>`.
- *Alternativa descartada:* um cadastro em `~/.config/dotfiles/perfis.json`,
  como o dos packs externos. Ele duplicaria o estado que o disco já tem e
  deixaria de fora os perfis criados à mão, como os `claude-1` e `claude-3` de
  hoje.

### D2. Módulo `perfis.rs` como única porta de entrada
Funções principais:
- `listar(home) -> Vec<Perfil>` (com `nome`, `pasta`, `email: Option<String>`
  e `padrao: bool`);
- `resolver(home, nome) -> Result<Perfil>`, que só aceita um nome presente em
  `listar`;
- `validar_nome_novo`;
- `criar(home, dotfiles, nome, agora)`;
- `alias(&Perfil)`;
- `script_login(&Perfil)`.

Todo comando Tauri que recebe `perfil: String` chama `resolver` antes de
qualquer outra coisa. Isso substitui a validação ad hoc em cada comando e
atende à spec "Perfil só por nome conhecido".

### D3. Ambiente da CLI montado num só lugar
Uma função `cli(home, &Perfil) -> Result<Command>` localiza o `claude` e
define o ambiente:
- `env("CLAUDE_CONFIG_DIR", pasta)` nos perfis não padrão;
- `env_remove("CLAUDE_CONFIG_DIR")` no perfil `claude`.

O `rodar()` atual é separado em duas partes: `rodar_comando(Command, ...)`,
que executa e trata a saída, e o `rodar(executavel, args, pasta)` de hoje,
mantido para o `acoes.rs`. `listar_marketplaces`, `garantir_marketplace*`,
`ativar`, `desativar`, `atualizar` e `atualizar_marketplace` passam a receber
o `&Perfil`.
- *Alternativa descartada:* chamar `std::env::set_var` no processo do app.
  Isso afetaria todas as threads e seria uma condição de corrida entre os
  comandos, que rodam em `spawn_blocking`.

### D4. Leituras por perfil
Passam a usar a pasta do perfil: `listar_packs` (o `settings.json` usado em
`ativo_global`), `ler_versoes` (o `installed_plugins.json`) e a nova
`instalados_no_perfil` (os pares projeto e pack no escopo local do perfil,
usados no `Projeto`). O `Projeto` ganha o campo `instalados: Vec<String>`
com os packs instalados no perfil selecionado. `packs_ativos` continua vindo
do projeto.

### D5. Desativar: o `ativo` final depende dos outros perfis
Depois do `plugin uninstall` no perfil selecionado, o app calcula
`ainda_usado`: se algum **outro** perfil de `listar` tem a entrada local
`(id, projeto)` no seu `installed_plugins.json`. Em seguida chama
`conferir_ativacao(projeto, id, ainda_usado)`, a mesma função do contorno
atual, que reescreve só a chave do pack e preserva as outras.

O caminho do projeto é comparado na forma gravada pela CLI e também na forma
canônica (`canonicalize`), porque a interface manda o caminho como foi achado
sob `~/dev`.

### D6. Ativar confere a instalação no perfil
Depois do `plugin install`, o app relê o `installed_plugins.json` do perfil.
Se faltar a entrada `(id, local, projeto)`, devolve um erro em vez de sucesso.

Verificado na tarefa 1.2 (Claude Code 2.1.345), com um perfil e um projeto
temporários:
- `plugin install --scope local` instala no perfil mesmo quando o
  `settings.local.json` do projeto já tem o pack em `true`. Não é preciso
  contorno; a checagem posterior fica só como proteção.
- `plugin uninstall --scope local` **remove** a chave de `enabledPlugins`, em
  vez de gravar `false`. Na D5, `conferir_ativacao(…, true)` regrava a chave
  quando outro perfil ainda usa o pack, e `conferir_ativacao(…, false)` não
  faz nada quando a chave já não existe, o que equivale a desativado.

### D7. Criação de perfil
- Usa `fs::create_dir`, não `create_dir_all`, para que uma pasta existente
  vire erro de forma atômica. Em seguida aplica permissão `0700`, a mesma que
  o Claude Code usa.
- Depois chama `aplicar_base` com a pasta nova.
- Se a base falhar no meio, a pasta fica e o erro é mostrado. Basta reaplicar
  a base pela tela Base com o perfil selecionado; nada é apagado
  automaticamente.

O nome segue `^[a-z0-9][a-z0-9-]{0,31}$`.

### D8. Login por terminal
`script_login` gera `claude` no perfil padrão e
`CLAUDE_CONFIG_DIR='<pasta>' claude` nos demais. A pasta é montada a partir de
um nome já validado, que não contém aspas. O script é executado pelo
`base::abrir_terminal` existente.

### D9. Interface
- `App.tsx` guarda o perfil selecionado e o inicializa com o comando
  `perfil_inicial`, que devolve o perfil cujo caminho é igual ao
  `CLAUDE_CONFIG_DIR` do processo, ou `claude`.
- O seletor (`<select data-testid="perfil-seletor-select">`) fica na `nav`.
- `TelaBase` e `TelaPacks` recebem `perfil` por prop e recarregam quando ele
  muda. Enquanto uma das duas roda um comando, o seletor de perfil fica
  travado; sem isso, o resultado de um comando apareceria na tela de outro
  perfil.
- Na `TelaPacks`, a marcação de cada projeto indica **instalado no perfil
  selecionado** (`Projeto.instalados`), e não "ativo no projeto". Como o
  `settings.local.json` é compartilhado, usar "ativo" deixaria marcado um
  projeto ativado por outro perfil, e não haveria como instalar o pack no
  perfil atual. Pelo mesmo motivo, o **Atualizar** só percorre os projetos
  onde o pack está instalado no perfil. O estado do projeto continua visível
  no aviso "ativo, não instalado neste perfil".
- Uma nova tela **Perfis** reúne a lista com e-mail, o login, o alias com
  botão de copiar, a criação e a dica do `/claude-hud:setup`. Isso mantém a
  Base focada em links e settings.
- O alias é copiado com `navigator.clipboard.writeText`. A linha fica também
  num `<input readonly>` selecionável, para o caso de a área de transferência
  falhar no WebKitGTK.

## Risks / Trade-offs

- **[Risco]** A CLI pode não instalar quando o projeto já está ativo por outro
  perfil. → Mitigação: a checagem da D6 transforma isso em erro visível, a
  tarefa de verificação vem antes da implementação e o contorno está
  previsto.
- **[Risco]** O caminho do projeto pode estar gravado de forma diferente no
  `installed_plugins.json` (symlink ou barra final) e a D5 errar o
  `ainda_usado`. → Mitigação: comparar na forma crua e na canônica, com teste
  dos dois casos.
- **[Trade-off]** Desativar num perfil, com outro ainda usando o pack, deixa o
  projeto ativo. O perfil que desativou passa a ver o pack como "ativo, não
  instalado aqui", e o Claude Code pode avisar que falta o plugin ao abrir o
  projeto nesse perfil. Esse é o comportamento escolhido; a interface mostra o
  estado.
- **[Risco]** Uma pasta `.claude-*` que não seja conta (cópia ou backup) vira
  perfil. → Aceito: ela aparece "sem login" e é inofensiva até alguém aplicar
  algo nela.
- **[Trade-off]** Mudar a assinatura dos comandos Tauri quebra a interface
  antiga. Não há outro consumidor, e backend e interface mudam no mesmo PR.

## Migration Plan

Não há migração de dados. Na primeira abertura, o perfil selecionado é
`claude`, que equivale ao comportamento de hoje. Para reverter, basta reverter
o PR: nenhum arquivo do usuário muda de formato.
