# Spec Delta

## Purpose

Permite ao app reconhecer, criar e selecionar perfis do Claude Code (uma pasta
de configuração por conta), para que a base e os packs sejam aplicados na
conta certa.

## ADDED Requirements

### Requirement: Descoberta de perfis
O app SHALL listar como perfis a pasta `~/.claude` (perfil `claude`) e cada pasta `~/.claude-<nome>` que exista na home (perfil `claude-<nome>`), nessa ordem: `claude` primeiro e os demais em ordem alfabética. Arquivos com esses nomes, que não sejam pastas, não são perfis.

#### Scenario: Máquina com três contas
- **WHEN** a home tem as pastas `.claude`, `.claude-1` e `.claude-3`
- **THEN** o app lista os perfis `claude`, `claude-1` e `claude-3`, nessa ordem

#### Scenario: Pasta que não segue o padrão
- **WHEN** a home tem `.claude-backup.json` (arquivo) e `.claudeX` (pasta)
- **THEN** nenhum dos dois aparece como perfil

### Requirement: E-mail da conta do perfil
Cada perfil SHALL exibir o e-mail da conta logada, lido do campo `oauthAccount.emailAddress` do `.claude.json` do perfil (`~/.claude.json` para o perfil `claude`, `<pasta>/.claude.json` para os demais). O app MUST NOT ler o arquivo `.credentials.json`.

#### Scenario: Perfil logado
- **WHEN** o `.claude.json` do perfil tem `oauthAccount.emailAddress`
- **THEN** o perfil aparece com esse e-mail

#### Scenario: Perfil sem login
- **WHEN** o `.claude.json` do perfil não existe, é inválido ou não tem `oauthAccount`
- **THEN** o perfil aparece marcado como "sem login", sem erro

### Requirement: Perfil selecionado
O app SHALL ter um seletor de perfil visível em todas as telas, que define o perfil usado nas telas Base e Packs. A tela Máquina SHALL continuar valendo para a máquina toda. Ao abrir o app, o perfil selecionado SHALL ser o que corresponde ao `CLAUDE_CONFIG_DIR` do processo, quando ele aponta para um perfil conhecido, ou `claude` nos demais casos.

#### Scenario: Troca de perfil
- **WHEN** o usuário seleciona `claude-1` e abre a tela Base
- **THEN** os links e as diferenças de settings mostrados são os de `~/.claude-1`

#### Scenario: Abertura pelo menu
- **WHEN** o app é aberto sem `CLAUDE_CONFIG_DIR`
- **THEN** o perfil selecionado é `claude`

### Requirement: Perfil só por nome conhecido
Toda operação que recebe um perfil vindo da interface SHALL aceitar apenas o nome de um perfil existente na lista de descoberta. O app MUST recusar caminhos, nomes desconhecidos ou nomes com `/`, `..` ou espaços, sem executar nenhum comando.

#### Scenario: Perfil inexistente
- **WHEN** a interface pede uma operação no perfil `claude-9`, que não existe
- **THEN** o app devolve o erro "perfil desconhecido: claude-9" e não executa nada

#### Scenario: Tentativa de caminho
- **WHEN** a interface envia o perfil `../etc`
- **THEN** o app recusa com erro e não lê nem grava nenhum arquivo

### Requirement: Criação de perfil
O usuário SHALL poder criar um perfil informando um nome que comece com letra ou dígito minúsculo e tenha só letras minúsculas, dígitos e hífens, com até 32 caracteres. O app cria `~/.claude-<nome>` e aplica nele a mesma base da tela Base. O app MUST recusar um nome inválido ou cuja pasta já exista.

#### Scenario: Criação bem-sucedida
- **WHEN** o usuário cria o perfil `freela`
- **THEN** a pasta `~/.claude-freela` passa a existir com os links da base e o `settings.json` do repositório, e o perfil `claude-freela` aparece na lista

#### Scenario: Nome já usado
- **WHEN** o usuário tenta criar `1` e `~/.claude-1` já existe
- **THEN** o app recusa com erro e não altera a pasta existente

#### Scenario: Nome inválido
- **WHEN** o usuário tenta criar `Meu Perfil` ou `a/b`
- **THEN** o app recusa com erro de nome inválido e não cria nada

### Requirement: Linha do alias
Depois de criar um perfil, e para qualquer perfil diferente de `claude`, o app SHALL mostrar a linha de alias `alias claude-<nome>='CLAUDE_CONFIG_DIR="$HOME/.claude-<nome>" claude'` com uma ação de copiar. O app MUST NOT editar arquivos de configuração do shell.

#### Scenario: Copiar o alias
- **WHEN** o usuário cria o perfil `freela` e usa a ação de copiar
- **THEN** a área de transferência recebe `alias claude-freela='CLAUDE_CONFIG_DIR="$HOME/.claude-freela" claude'`, e nenhum arquivo do shell é alterado

### Requirement: Login no perfil
O app SHALL oferecer, para o perfil selecionado, uma ação que abre um terminal rodando o Claude Code com o `CLAUDE_CONFIG_DIR` daquele perfil, para o usuário fazer o login. O perfil `claude` roda sem `CLAUDE_CONFIG_DIR`.

#### Scenario: Login em perfil novo
- **WHEN** o usuário seleciona `claude-freela` e usa a ação de login
- **THEN** abre um terminal rodando `claude` com `CLAUDE_CONFIG_DIR` igual a `~/.claude-freela`

### Requirement: Base aplicada no perfil selecionado
A tela Base SHALL conferir e aplicar os links e a mescla do `settings.json` na pasta do perfil selecionado, com o backup dentro da pasta desse perfil, e o mesmo comportamento que hoje existe para `~/.claude`.

#### Scenario: Aplicar base num perfil pessoal
- **WHEN** o perfil selecionado é `claude-3` e o usuário aplica a base
- **THEN** só `~/.claude-3` é alterado, e o que for substituído vai para `~/.claude-3/backups/dotfiles-<data>/`
