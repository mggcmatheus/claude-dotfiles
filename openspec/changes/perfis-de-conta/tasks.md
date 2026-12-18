# Tasks

## 1. Branch e verificação da CLI

- [x] 1.1 Criar a branch `feat/perfis-de-conta` a partir da `main` atualizada e verificar com `git status` que o único item não rastreado é `openspec/`
- [x] 1.2 Verificar num repositório descartável em `~/dev`, usando um perfil temporário `~/.claude-teste`, se `claude plugin install gamedev@dotfiles --scope local` instala de fato quando o `.claude/settings.local.json` do projeto já tem `gamedev@dotfiles: true` (D6). Registrar o resultado no design.md, decidindo se o contorno de tirar a chave entra na tarefa 3.5. Ao final, remover o projeto e o perfil temporários (com confirmação do usuário)

## 2. Backend: módulo de perfis

- [x] 2.1 Criar `app/src-tauri/src/perfis.rs` com `Perfil`, `listar` e `resolver` (D1, D2), com testes em pasta temporária cobrindo ordem, pasta vs. arquivo, `.claudeX`, nome desconhecido e `../etc`; verificar com `cargo test perfis`
- [x] 2.2 Ler o e-mail de `oauthAccount.emailAddress` (`~/.claude.json` no perfil padrão e `<pasta>/.claude.json` nos demais), com testes de arquivo ausente, JSON inválido e campo ausente, sem acessar `.credentials.json`; verificar com `cargo test perfis`
- [x] 2.3 Implementar `validar_nome_novo` e `criar` (D7: `create_dir`, permissão `0700`, `aplicar_base`), com testes de nome inválido, pasta existente intacta e criação com links e settings; verificar com `cargo test perfis`
- [x] 2.4 Implementar `alias` e `script_login` (D8), com testes de texto exato para o perfil padrão e para um perfil com sufixo; verificar com `cargo test perfis`
- [x] 2.5 Expor em `lib.rs` os comandos `listar_perfis`, `perfil_inicial`, `criar_perfil` e `abrir_login_perfil`, e fazer `estado_base` e `aplicar_base` receberem `perfil` e usarem `resolver`; verificar com `cargo clippy -q -- -D warnings` e `cargo test -q`

## 3. Backend: packs por perfil

- [x] 3.1 Separar `rodar` em `rodar_comando(Command, …)` e o `rodar` atual, sem mudar o comportamento do `acoes.rs`, e criar `cli(home, &Perfil)` com `env`/`env_remove` (D3), com teste que confere o ambiente montado para os dois tipos de perfil; verificar com `cargo test -q`
- [x] 3.2 Passar o `&Perfil` a `listar_marketplaces`, `garantir_marketplace`, `garantir_marketplace_externo`, `atualizar_marketplace`, `ativar`, `desativar` e `atualizar`, e o parâmetro `perfil` aos comandos Tauri correspondentes; verificar com `cargo clippy -q -- -D warnings`
- [x] 3.3 Fazer `listar_packs` (`ativo_global`) e `ler_versoes` lerem os arquivos do perfil, e adicionar `instalados` ao `Projeto` (D4), com testes de "ativo no projeto e não instalado no perfil" e de "defasado só num perfil"; verificar com `cargo test packs`
- [x] 3.4 Implementar em `desativar` o cálculo de `ainda_usado` entre os outros perfis, com caminho cru e canônico (D5), com testes dos cenários "outro perfil ainda usa" e "último perfil"; verificar com `cargo test packs`
- [x] 3.5 Em `ativar`, conferir a entrada no `installed_plugins.json` do perfil depois do `install` e devolver erro se ela faltar (D6), aplicando o contorno se a tarefa 1.2 mostrar que ele é necessário, com teste da checagem; verificar com `cargo test packs`
- [x] 3.6 Atualizar o teste ignorado `imprime_packs_e_projetos_reais` para receber o perfil por variável de ambiente e rodá-lo em modo só leitura com `cargo test -- --ignored --nocapture imprime_packs`, conferindo que `claude-1` mostra o `gamedev` como não instalado

## 4. Interface

- [x] 4.1 Adicionar em `App.tsx` o estado do perfil, inicializado por `perfil_inicial`, e o seletor `perfil-seletor-select` na `nav`, além do botão `nav-perfis-button`; verificar com `pnpm -s lint` e `pnpm -s build`
- [ ] 4.2 Fazer `TelaBase` receber `perfil`, enviá-lo nos `invoke` e recarregar ao trocar de perfil, mostrando a pasta do perfil no cabeçalho (`base-perfil-texto`); verificar trocando de perfil no `pnpm tauri dev` e conferindo que os links listados mudam de pasta
- [ ] 4.3 Fazer `TelaPacks` receber `perfil`, enviá-lo em todos os `invoke` e mostrar por projeto o estado "ativo, não instalado neste perfil" (`projetos-nao-instalado-aviso`); verificar no `pnpm tauri dev` com `claude-1` selecionado num projeto que tenha `gamedev` instalado só em `claude`
- [ ] 4.4 Criar `TelaPerfis.tsx` com a lista de perfis e e-mail ou "sem login" (`perfis-lista`, `perfis-item-card`), o login (`perfis-login-button`), o alias com cópia (`perfis-alias-input`, `perfis-alias-copiar-button`), a criação (`perfis-nome-input`, `perfis-criar-button`, `perfis-erro-mensagem`) e a dica do `/claude-hud:setup`; verificar no `pnpm tauri dev` criando e depois removendo à mão um perfil de teste
- [x] 4.5 Documentar no `README.md` a tela Perfis, o seletor global e a regra de desativação entre perfis; verificar relendo a seção de uso do app em relação ao comportamento implementado

## 5. Verificação integrada

- [x] 5.1 Rodar `make check` e `make app-check` no `~/dotfiles` e verificar que passam sem erros
- [x] 5.2 Rodar `openspec validate perfis-de-conta --strict` e verificar que passa

## Workflow follow-up

- Revisar o diff completo e abrir o PR da branch `feat/perfis-de-conta`.
- Arquivar a change (`openspec archive perfis-de-conta`) depois do merge, para gerar as specs principais em `openspec/specs/`.
