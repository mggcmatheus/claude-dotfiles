# Proposal

## Why

O Claude Code roda com várias contas na mesma máquina, uma por pasta de
configuração (`~/.claude` para o trabalho, `~/.claude-<nome>` para as
pessoais, escolhidas pelo `CLAUDE_CONFIG_DIR` de cada alias). O app só conhece
`~/.claude`, ou a pasta herdada do processo: a base só é aplicada nela e os
packs só são instalados nela. Por isso, por exemplo, o `gamedev` de um projeto
pessoal acabou instalado na conta do trabalho, e uma conta nova precisa ser
montada à mão.

## What Changes

- O app passa a reconhecer **perfis**: `~/.claude` (perfil `claude`) e cada
  `~/.claude-<nome>` (perfil `claude-<nome>`). Cada perfil mostra o e-mail da
  conta logada, quando houver.
- Um **seletor de perfil global**, ao lado da navegação, vale para as telas
  Base e Packs. A tela Máquina continua valendo para a máquina toda.
- **Criar perfil**: o usuário informa um nome; o app cria `~/.claude-<nome>`,
  aplica a base nele e mostra a linha do alias para o shell, com um botão de
  copiar. O app não edita arquivo de shell.
- **Login no perfil**: um botão abre um terminal rodando o Claude Code com o
  `CLAUDE_CONFIG_DIR` do perfil, para o usuário fazer o login.
- A **Base** confere e aplica links e settings no perfil selecionado.
- Os **Packs** são instalados, atualizados e desinstalados no perfil
  selecionado. A lista de projetos mostra também se o pack está instalado
  nesse perfil.
- **Desativar** um pack desinstala só no perfil selecionado. O
  `.claude/settings.local.json` do projeto, que é compartilhado entre os
  perfis, só fica com `false` quando nenhum outro perfil ainda tem o pack
  instalado nesse projeto. Hoje, desativar desliga o pack para qualquer conta.
- **BREAKING (interno)**: os comandos Tauri de base e de packs passam a exigir
  o parâmetro `perfil`. A interface é atualizada junto; não há outros
  consumidores.

## Capabilities

### New Capabilities

- `perfis-de-conta`: descoberta, criação e login de perfis do Claude Code
  (`~/.claude` e `~/.claude-<nome>`), seleção do perfil ativo no app e
  aplicação da base no perfil escolhido.
- `packs-por-perfil`: ativação, atualização e desativação de packs no perfil
  escolhido, incluindo o estado de instalação por perfil e a regra que
  preserva a ativação do projeto quando outro perfil ainda usa o pack.

### Modified Capabilities

(nenhuma: o repositório ainda não tem specs)

## Impact

- **Rust** (`app/src-tauri/src`): novo módulo `perfis.rs`; `lib.rs` (comandos
  novos e o parâmetro `perfil`); `packs.rs` (a CLI roda com o
  `CLAUDE_CONFIG_DIR` do perfil, e a desativação considera os outros perfis);
  `base.rs` passa a ser chamado com o diretório do perfil, sem mudança de
  lógica.
- **Interface** (`app/src`): `App.tsx` (seletor e estado do perfil);
  `TelaBase.tsx` e `TelaPacks.tsx` (recebem o perfil); nova tela ou seção para
  criar perfil e fazer login, com `data-testid` nos elementos novos.
- **Arquivos do usuário**: cria `~/.claude-<nome>` só quando o usuário pede;
  lê `<perfil>/.claude.json` (ou `~/.claude.json` no perfil `claude`) apenas
  para obter o e-mail. Nunca lê `.credentials.json`.
- Sem dependências novas.
