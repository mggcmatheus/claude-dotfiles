# Spec Delta

## Purpose

Faz a ativação, a atualização e a desativação de packs acontecer no perfil do
Claude Code escolhido, sem que a desativação num perfil desligue o pack para
os outros perfis que ainda o usam no mesmo projeto.

## ADDED Requirements

### Requirement: Comandos da CLI no perfil selecionado
Toda chamada ao Claude Code feita pela tela Packs (registro e atualização de marketplace e instalação, atualização e desinstalação de plugin) SHALL rodar com o `CLAUDE_CONFIG_DIR` do perfil selecionado. No perfil `claude`, a chamada roda sem essa variável.

#### Scenario: Ativar num perfil pessoal
- **WHEN** o perfil selecionado é `claude-1` e o usuário ativa o `gamedev` num projeto
- **THEN** o marketplace e o plugin ficam registrados em `~/.claude-1/plugins`, e `~/.claude/plugins` não é alterado

#### Scenario: Perfil padrão
- **WHEN** o perfil selecionado é `claude` e o app foi aberto com `CLAUDE_CONFIG_DIR` apontando para outra pasta
- **THEN** a CLI roda sem `CLAUDE_CONFIG_DIR` e usa `~/.claude`

### Requirement: Estado de instalação por perfil
A lista de projetos SHALL mostrar, além dos packs ativos no projeto, quais deles estão instalados no perfil selecionado. Um pack ativo no projeto e não instalado no perfil selecionado SHALL aparecer como pendente nesse perfil. Versões e packs defasados SHALL vir do perfil selecionado.

#### Scenario: Ativo no projeto por outro perfil
- **WHEN** o projeto tem `gamedev@dotfiles` ativo no `.claude/settings.local.json`, ele está instalado só no perfil `claude` e o perfil selecionado é `claude-1`
- **THEN** o projeto mostra o `gamedev` como ativo, mas não instalado em `claude-1`

#### Scenario: Defasado só num perfil
- **WHEN** o `gamedev` está numa versão antiga no `claude` e na atual no `claude-1`
- **THEN** o projeto aparece defasado com o `claude` selecionado e em dia com o `claude-1` selecionado

### Requirement: Ativos globais por perfil
O aviso de pack ativo no escopo user SHALL considerar o `settings.json` do perfil selecionado.

#### Scenario: Global só num perfil
- **WHEN** o `claude-hud@claude-hud` está ativo no `settings.json` de `claude-1` e não no de `claude`
- **THEN** o aviso de ativo global aparece com `claude-1` selecionado e não aparece com `claude`

### Requirement: Desativação preserva outros perfis
Desativar um pack num projeto SHALL desinstalar o pack apenas no perfil selecionado. O `.claude/settings.local.json` do projeto SHALL ficar com o pack em `true` se outro perfil ainda tiver o pack instalado nesse projeto; caso contrário, o pack SHALL ficar desativado no projeto (chave ausente ou `false`).

#### Scenario: Outro perfil ainda usa o pack
- **WHEN** o `gamedev` está instalado no projeto pelos perfis `claude` e `claude-1`, e o usuário o desativa com `claude-1` selecionado
- **THEN** o pack é desinstalado só em `claude-1`, e o `settings.local.json` do projeto continua com `gamedev@dotfiles: true`

#### Scenario: Último perfil a usar o pack
- **WHEN** o `gamedev` está instalado no projeto só pelo perfil `claude-1`, e o usuário o desativa com `claude-1` selecionado
- **THEN** o pack é desinstalado em `claude-1`, e o `settings.local.json` do projeto deixa de ter `gamedev@dotfiles` ativo

### Requirement: Ativação instala de fato no perfil
Ativar um pack num projeto em que ele já está ativo por outro perfil SHALL deixar o pack instalado no perfil selecionado. Se a CLI responder sucesso sem registrar a instalação no perfil, o app SHALL informar o erro no log, em vez de dar a ativação como concluída.

#### Scenario: Projeto já ativo por outro perfil
- **WHEN** o `gamedev` está ativo no projeto e instalado só em `claude`, e o usuário o ativa com `claude-1` selecionado
- **THEN** o `installed_plugins.json` de `claude-1` passa a ter o `gamedev@dotfiles` no escopo local desse projeto

#### Scenario: CLI não registra a instalação
- **WHEN** a CLI termina com sucesso, mas o `installed_plugins.json` do perfil não tem a entrada do projeto
- **THEN** o app mostra um erro dizendo que o pack não ficou instalado no perfil
