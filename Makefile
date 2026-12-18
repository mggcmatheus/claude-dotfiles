SHELL_FILES := $(wildcard scripts/*.sh claude/hooks/*.sh packs/*/hooks/*.sh)
SHFMT := shfmt -i 2 -ci
SETTINGS_SCHEMA := https://json.schemastore.org/claude-code-settings.json

# Pacote do app conforme o sistema: instalador .exe (NSIS) no Windows,
# AppImage no Linux.
ifeq ($(OS),Windows_NT)
APP_BUNDLES := nsis
else
APP_BUNDLES := appimage
# O strip do linuxdeploy falha com bibliotecas de distribuições novas (ex.:
# Arch/Manjaro); sem strip o AppImage só fica um pouco maior.
export NO_STRIP := true
endif

.PHONY: check lint schema agents agents-eval skills-eval hooks packs fmt app app-check app-dev help

## Verificações da configuração (rodar antes de commitar)
check: lint schema agents hooks packs

lint:
	shellcheck $(SHELL_FILES)
	$(SHFMT) -d $(SHELL_FILES)

# Schema oficial do settings.json, publicado na SchemaStore.
schema:
	uvx -q check-jsonschema --schemafile $(SETTINGS_SCHEMA) claude/settings.json $(wildcard claude/perfis/*/settings.json)

agents:
	scripts/check-agents.sh

# Hooks dos packs (guardas e formatador), com chamadas simuladas.
hooks:
	scripts/check-hooks.sh

# Fora do `check` porque chama o Claude uma vez por caso (gasta tokens).
## Eval de roteamento: o agente principal escolhe o agente certo? (PACK=gamedev)
agents-eval:
	scripts/eval-agents.sh $(or $(PACK),gamedev)

# Fora do `check` pelo mesmo motivo do agents-eval.
## Eval de skills: a description leva à skill certa? (PACK=gamedev)
skills-eval:
	scripts/eval-skills.sh $(or $(PACK),gamedev)

# Manifestos dos packs e do marketplace local, pelos schemas oficiais do
# Claude Code. Os avisos de licença e ícone são do diretório público de
# plugins e não se aplicam aqui.
packs:
	claude plugin validate . >/dev/null
	@for pack in packs/*/; do \
		claude plugin validate "$$pack" >/dev/null || exit 1; \
		echo "ok      $$pack"; \
	done

## Formata os scripts shell
fmt:
	$(SHFMT) -w $(SHELL_FILES)

# Fora do `check` porque a primeira compilação do Tauri leva minutos.
## Verificações do app: testes e clippy do Rust, lint e build da interface
app-check:
	cd app && pnpm install --frozen-lockfile
	cd app/src-tauri && cargo fmt --check && cargo clippy -q -- -D warnings && cargo test -q
	cd app && pnpm -s lint && pnpm -s build

## Verifica e gera o pacote do app (AppImage no Linux, .exe no Windows)
app: app-check
	cd app && pnpm tauri build --bundles $(APP_BUNDLES)
	@echo "pacote em app/src-tauri/target/release/bundle/$(APP_BUNDLES)/"

## Abre o app em modo de desenvolvimento
app-dev:
	cd app && pnpm tauri dev

## Lista os alvos documentados
help:
	@awk '/^## /{desc=substr($$0,4); next} /^[a-z-]+:/ && desc{split($$0,t,":"); printf "  %-10s %s\n", t[1], desc} {desc=""}' $(MAKEFILE_LIST)
