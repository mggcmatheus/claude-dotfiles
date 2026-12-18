# claude-dotfiles

Configuração pessoal do Claude Code e o app **dotfiles**, que instala e mantém
tudo numa máquina: pré-requisitos, a configuração base em `~/.claude` e os
**packs** (agentes, skills e LSP) ativados só nos projetos escolhidos.

## Máquina nova

1. Instale o GitHub CLI pelo gerenciador de pacotes (`sudo pacman -S
   github-cli`, `sudo apt install gh` ou `sudo dnf install gh`) e faça login:

   ```sh
   gh auth login
   ```

2. Baixe e abra o app:

   ```sh
   gh release download -R mggcmatheus/claude-dotfiles -p '*.AppImage'
   chmod +x dotfiles_*.AppImage && ./dotfiles_*.AppImage
   ```

3. No app, nesta ordem (o seletor de perfil, ao lado da navegação, define a
   conta usada em Base e Packs; Máquina vale para a máquina toda):
   - **Máquina:** instale o que estiver com ✗ (Git, Claude Code, RTK, as
     skills de terceiros). O que pede senha de `sudo` ou é interativo abre um
     terminal; o resto roda no app e mostra o log. Clique em **Clonar** no
     item "Repositório dotfiles" e em **Entrar** em "Conta do Claude".
   - **Base:** confira os links da pasta do perfil (`~/.claude` ou
     `~/.claude-<nome>`) e as diferenças do `settings.json` e clique em
     **Aplicar base**. O que for substituído vai para
     `<pasta do perfil>/backups/dotfiles-<data>/`.
   - **Packs:** escolha o pack, marque os projetos e clique em **Aplicar**.
     "Packs externos" (abaixo) é só para plugins de marketplaces de
     terceiros.
   - **Perfis** (se usar mais de uma conta): crie o perfil, faça o login
     nele e cole a linha do alias no `~/.zshrc` (detalhes abaixo).

4. Uma vez por máquina e por perfil, dentro do Claude Code:
   `/claude-hud:setup` para a statusline (o caminho do node muda por
   máquina). As opções de exibição do HUD vêm do **Aplicar base** (tela Base),
   que copia `claude/claude-hud.json` para o perfil selecionado.

## Uso no dia a dia

### Tela Máquina

Um item por pré-requisito, com o estado e as ações que cabem a ele:

| Item | Ações |
|---|---|
| Git, GitHub CLI, .NET | Instalar; **Atualizar sistema** só aparece quando há versão nova (no Arch/Manjaro roda `sudo pacman -Syu`, o sistema todo) |
| Login no GitHub, Conta do Claude | Entrar / Sair |
| Repositório dotfiles | Clonar / Verificar atualização (`git pull --ff-only`, só funciona na `main`) |
| RTK | Instalar / Atualizar. A tela consulta a última release no GitHub (timeout de 3 s, cache de 24 h em `~/.cache/dotfiles/versoes.json`): em dia não mostra botão, com versão nova avisa no detalhe. Sem rede ou resposta inesperada, volta a "Verificar atualização" |
| Roslyn (e qualquer requisito com `versao_nuget` no `requisitos.json`) | Mesma consulta, no NuGet, contra a versão de `dotnet tool list -g`. Quem instalou pré-versão (`--prerelease`) acompanha as pré-versões |
| Claude Code, skills de terceiros | Instalar / Verificar atualização (sempre visível; o comando descobre se há versão nova). O Claude Code não consulta versão: o instalador nativo publica antes do npm |

### Seletor de perfil

Cada conta do Claude Code é um **perfil**, uma pasta de configuração:
`~/.claude` (perfil `claude`) e cada `~/.claude-<nome>` (perfil
`claude-<nome>`). O seletor ao lado da navegação mostra o e-mail da conta
logada, ou "sem login", e define o perfil usado nas telas Base e Packs. O
app abre no perfil do `CLAUDE_CONFIG_DIR` com que foi iniciado, ou em
`claude`.

### Tela Perfis

- **Criar:** informe o nome (`freela` cria `~/.claude-freela`, comando
  `claude-freela`); o app cria a pasta e aplica a base nela.
- **Login:** **Fazer login neste perfil** abre um terminal com o Claude Code
  no perfil selecionado.
- **Alias:** o app não edita o shell. Copie a linha do alias (ou selecione-a
  no campo) e cole no `~/.zshrc`.
- Depois de criar e logar, rode `/claude-hud:setup` dentro do perfil para
  ter a statusline.

### Tela Base

Mostra os links da pasta do perfil selecionado para este repositório e o que
o `settings.json` dela tem de diferente do repositório (a `statusLine` fica
de fora). **Aplicar base** cria os links e mescla o settings: o repositório
prevalece e as chaves que só existem no perfil ficam, exceto as listadas em
`claude/settings-remover.json`: um array de caminhos com `.` entre os níveis
(`["tui", "env.FOO"]`), que a mescla apaga do perfil e a tela marca como
"será removida". Uma chave não pode estar no `settings.json` e nessa lista ao
mesmo tempo (a base falha antes de criar links), e chave com `.` no próprio
nome não pode ser listada. Para tirar do perfil algo que saiu do
`settings.json`, acrescente o caminho à lista; ela pode ser esvaziada depois
que todos os perfis aplicarem.

Quando as contas divergem, a sobreposição por perfil fica em
`claude/perfis/<nome>/settings.json` (e `settings-remover.json`), onde
`<nome>` é o do perfil (`claude`, `claude-1`...). Os dois são opcionais: a
sobreposição vence a base nas chaves em comum, e a lista do perfil soma com a
global. Vale só para o `settings.json`; links (agents, rules, skills) são
iguais para todos. Renomear a pasta de um perfil desliga a sobreposição dele.

### Tela Packs

- **Ativar e desativar por projeto:** selecione o pack, busque os projetos
  (os repositórios git em `~/dev`, até 6 níveis), marque e clique em
  **Aplicar**. "Marcar todos os filtrados" ajuda com muitos projetos. Nada
  roda antes do Aplicar, e a barra mostra o progresso.
- **Atualizar:** depois de mudar um pack, suba a `version` do
  `plugin.json` e clique em **Atualizar**. O app relê o marketplace e roda
  `claude plugin update` em cada projeto onde o pack já está ativo (o
  install guarda uma cópia por versão, então sem subir a versão nada muda).
  Reinicie as sessões abertas nesses projetos.
- A ativação é no escopo **local** do projeto (`.claude/settings.local.json`,
  fora do git), então cada projeto carrega só os packs dele.
- Instalar, atualizar e desinstalar valem só para o perfil selecionado. O
  `settings.local.json` é do projeto, compartilhado entre os perfis: desativar
  desinstala o pack só no perfil selecionado, e o projeto só fica desativado
  se nenhum outro perfil ainda tiver o pack instalado nele. Um pack ativo no
  projeto e não instalado no perfil aparece como "ativo, não instalado neste
  perfil". A marcação de cada projeto indica se o pack está instalado **no
  perfil selecionado**: marque para instalar nele mesmo que outro perfil já
  tenha ativado o projeto.
- Se um pack estiver ativo no escopo **user** do perfil (em todos os
  projetos), o card
  avisa e mostra o comando para desativar lá.

### Packs externos

Plugins de outros marketplaces, que não são seus, **não ficam neste
repositório**. Cadastre os externos na aba Packs, em "Packs externos": nome do pack,
nome e URL do marketplace e nome do plugin. O cadastro fica em
`~/.config/dotfiles/packs-externos.json`. Na primeira ativação, o app
registra o marketplace na máquina. "Remover cadastro" não desinstala nada.

## O que está no repositório

| Caminho | O que é | Como chega em `~/.claude` |
|---|---|---|
| `claude/CLAUDE.md`, `claude/RTK.md` | instruções globais | link |
| `claude/rules/` | regras importadas pelo CLAUDE.md (git, frontend) | link |
| `claude/agents/` | subagentes explorador, executor, verificador | link |
| `claude/output-styles/` | estilos de resposta | link |
| `claude/skills/<nome>/` | skills próprias | link, uma por skill |
| `claude/hooks/` | hooks da base (`guarda-git.sh`: commit, branch e `git add` de segredo) | chamado de `~/dotfiles/claude/hooks/` pelo `settings.json` |
| `scripts/` | verificações do repositório e ferramentas de uso (abaixo) | rodados à mão ou por agente |
| `claude/settings.json` | modelo, hooks, permissões, plugins, env | mesclado |
| `claude/settings-remover.json` | caminhos do `settings.json` a apagar do perfil | aplicado na mescla |
| `claude/perfis/<nome>/` | `settings.json` e `settings-remover.json` só daquele perfil | mesclado sobre a base |
| `claude/skills-terceiros.json` | skills de terceiros instaladas pela tela Máquina | via `npx skills add` |
| `claude/claude-hud.json` | opções de exibição do claude-hud | cópia (não link), feita pelo **Aplicar base** em `plugins/claude-hud/config.json` |
| `packs/<nome>/` | packs (plugins) ativados por projeto | marketplace local `dotfiles` |
| `app/` | o app (Tauri 2: Rust + React) | release no GitHub |

Fica de fora: login, transcripts, memórias, cache, histórico e as skills
sincronizadas de cada conta (`skills/synced/`).

### Ferramentas em `scripts/`

- `guarda-git.sh` (em `claude/hooks/`): bloqueia commit fora de Conventional
  Commits, `Co-Authored-By`, branch fora de `tipo/descricao-em-kebab-case` e
  `git add` de `.env`. `GUARDA_GIT_OFF=1` desliga, para repositório com outra
  convenção. Só vale depois de **Aplicar base** (o hook entra pelo
  `settings.json`).
- `anti-mascaramento.sh [base]`: aponta no diff teste desligado ou apagado,
  asserção removida e aviso ou lint silenciado. O `verificador` roda e
  repassa; é informativo.
- `memoria-compartilhada.sh [--aplicar]`: a memória automática é por perfil
  (`projects/<projeto>/memory`); o script junta o mesmo projeto de vários
  perfis numa pasta só, `~/.local/share/claude-memoria/`, e troca cada
  `memory/` por um link. Mostra o plano sem `--aplicar` e guarda o original em
  `<perfil>/backups/`. Rode de novo quando um projeto novo aparecer em mais de
  um perfil.
- `uso-por-agente.sh [dias]`: tokens por agente e modelo, lidos dos
  transcritos de todos os perfis.

### Packs disponíveis

- **`gamedev`**: skills `simulacao-deterministica`, `netcode-autoritativo`,
  `evolucao-de-protocolo`, `unity-dots`, `orcamento-de-desempenho`,
  `renderizacao-e-gpu`, `balanceamento-e-economia`, `design-de-niveis`,
  `gestao-de-canone`, `geracao-procedural-de-mundo`, `persistencia-de-mmo`,
  `pipeline-de-assets`, `narrativa-e-dialogos`,
  `validacao-de-fluxos-de-jogo` e `observabilidade-de-mmo` (o conhecimento
  de domínio fica nas skills, que o agente principal usa direto em tarefa
  simples e os agentes carregam por
  `skills:`); LSP de C# com o Roslyn; e agentes especialistas, que o agente
  principal aciona pela `description` quando a tarefa pede (sem orquestrador
  nem cadeia obrigatória). Os especialistas não fixam modelo e herdam o
  `CLAUDE_CODE_SUBAGENT_MODEL`; em código onde erro sutil escapa dos testes,
  passe `model: "opus"` na chamada do Agent:

  | Agente | Função | Ferramentas |
  |---|---|---|
  | `game-architect` | arquitetura e plano de implementação | só leitura |
  | `game-code-reviewer` | revisão de código de jogo: servidor, simulação, cliente ECS, gameplay | só leitura |
  | `protocol-reviewer` | compatibilidade de `.proto` e consumidores (Sonnet) | só leitura |
  | `unity-test-runner` | roda os testes do cliente Unity e resume falhas (Haiku) | `Bash`, `Read` |
  | `game-server-engineer` | servidor autoritativo, tick, persistência | todas |
  | `network-engineer` | transporte, replicação, predição, latência | todas |
  | `unity-engineer` | Unity, C#, DOTS, URP, assets, editor | todas |
  | `performance-engineer` | profiling e otimização com medição | todas |
  | `shader-engineer` | shaders, iluminação, VFX, custo de GPU | todas |
  | `game-designer` | mecânicas, economia, balanceamento | leitura + grava em `propostas/` |
  | `level-designer` | espaço, navegação, encontros | leitura + grava em `propostas/` |
  | `worldbuilder` | culturas, ecossistemas, política | leitura + grava em `propostas/` |
  | `narrative-designer` | personagens, diálogos, missões | leitura + grava em `propostas/` |
  | `canon-keeper` | consistência com o cânone aprovado | `Read`, `Grep`, `Glob` |

  Os criativos produzem propostas, nunca cânone: a skill `gestao-de-canone`
  traz a convenção padrão (`status: proposta | aprovado | obsoleto` e uma
  pasta `propostas/`), que o projeto pode substituir pela própria.

  **Guarda de permissões** (`packs/gamedev/hooks/guarda-agentes.sh`): o
  Claude Code ignora `hooks` no frontmatter de agente de plugin, então um
  hook `PreToolUse` do pack lê o `agent_type` da chamada e bloqueia, nos
  agentes de leitura, `Bash` que escreve em arquivo ou mexe no git, e, nos
  criativos, `Write`/`Edit` fora de uma pasta `propostas/` do projeto. O
  agente principal e os demais agentes não passam por ela. É rede de
  segurança contra engano, não sandbox: um comando ofuscado passa. Testada
  com chamadas simuladas em `make check`.

  O roteamento é conferido por `make agents-eval` (casos em
  `packs/gamedev/evals/roteamento.tsv`).
  Pré-requisitos (`packs/gamedev/requisitos.json`):
  .NET SDK, `roslyn-language-server` e `jq`, instaláveis pela tela Máquina ou
  Packs. Num projeto Unity, o Roslyn só enxerga o cliente depois que o
  editor gera os `.csproj`: Preferences → External Tools → External Script
  Editor (VS Code ou Visual Studio) → Regenerate project files.

## Manter o repositório

- **Arquivos com link** (CLAUDE.md, agents, rules, skills): editar em
  `~/.claude` já altera o repositório; basta commitar. Na outra máquina, use
  "Verificar atualização" do repositório na tela Máquina (ou `git pull`).
- **settings.json**: o Claude Code reescreve o arquivo local, então o que ele
  muda (`/config`, ativar plugin) não chega aqui sozinho. A tela **Base**
  mostra a diferença; copie para `claude/settings.json` o que quiser levar.
- **claude-hud**: é cópia porque o plugin ignora `config.json` que seja
  symlink. O **Aplicar base** copia `claude/claude-hud.json` para o perfil
  selecionado; se o perfil já tinha outro `config.json`, o original vai para
  `backups/dotfiles-<data>/claude-hud.json`. Depois de um
  `/claude-hud:configure`, copie
  `~/.claude/plugins/claude-hud/config.json` para `claude/claude-hud.json`,
  senão o próximo Aplicar base desfaz a mudança.
- **Skill própria nova**: crie em `claude/skills/<nome>/` e clique em
  **Aplicar base** para criar o link.
- **Skill de terceiro nova**: acrescente em `claude/skills-terceiros.json`;
  ela aparece na tela Máquina com "Instalar".
- **Pack novo**: crie `packs/<nome>/` como plugin do Claude Code (manifesto
  em `.claude-plugin/plugin.json`, skills, agentes, `.lsp.json`) e registre em
  `.claude-plugin/marketplace.json`. Pré-requisitos opcionais em
  `packs/<nome>/requisitos.json` (`comando`, `instalar`/`atualizar` em argv
  ou `pacotes` por gerenciador). Aparece na tela Packs sem mudar o app.

## Verificar

```sh
make help        # lista os alvos
make check       # shellcheck, shfmt, schema do settings.json, agentes, hooks e packs
make agents-eval # roteamento dos agentes de um pack (chama o Claude, gasta tokens)
make app-check   # testes e clippy do Rust, lint e build da interface
make app         # app-check + gera o pacote (AppImage no Linux, .exe no Windows)
```

O pacote sai em `app/src-tauri/target/release/bundle/` (`appimage/` ou `nsis/`).

O `settings.json` é validado contra o schema oficial
(`https://json.schemastore.org/claude-code-settings.json`), e os packs e o
marketplace com `claude plugin validate`. O `scripts/check-agents.sh` confere
o frontmatter dos agentes da base e dos packs, que não tem schema publicado:
`model`/`effort` válidos, skills de `skills:` existentes, ferramentas de
`tools`/`disallowedTools` conhecidas, `description` de até 400 caracteres e
bloqueio completo de escrita (`Write`, `Edit` e `NotebookEdit` juntos). Precisa de `uvx`,
`shellcheck` e `shfmt`.

## Desenvolver o app

```sh
make app-dev   # abre o app em modo de desenvolvimento (recarrega a interface)
```

- Lógica em `app/src-tauri/src/` (um módulo por assunto: `maquina`, `base`,
  `packs`, `externos`, `acoes`); a interface só manda item e ação, e os
  comandos saem de tabelas no Rust.
- Diagnóstico da máquina sem abrir a janela:
  `cd app/src-tauri && cargo test -- --ignored --nocapture` (só leitura).
- Evite salvar arquivos com uma ação longa rodando no `make app-dev`: o
  recarregamento da interface pode interromper a sequência.
- O antigo `install.sh` foi aposentado; se precisar dele, está na tag
  `v0.1.0` (`git show v0.1.0:install.sh`).

### Nova versão

1. Suba `version` em `app/src-tauri/tauri.conf.json` e faça o merge.
2. Crie a tag: `git tag -a v<versão> -m "..." && git push origin v<versão>`.
3. O workflow `release-app` confere a versão, roda os testes, gera o
   AppImage no Ubuntu 22.04 e o anexa à release.
