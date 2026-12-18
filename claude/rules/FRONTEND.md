# Frontend – data-testid

Os frontends usam Playwright para testes de fluxo e para gerar as capturas
da documentação, e os seletores precisam ser estáveis. Ao criar ou alterar um
componente ou página de frontend:

- Botões, inputs, selects, tabs, modais, CTAs, elementos clicáveis, cards
  importantes e containers usados em captura levam `data-testid`.
- Valor em kebab-case no formato `contexto-elemento-acao`, com a ação só
  quando houver uma (`login-submit-button`, `client-dashboard-card`), nunca
  genérico (`button`, `card`).
- **Itens repetidos** (linhas, cards de lista) levam todos o mesmo valor, e o
  teste os distingue pelo container ou com `filter`. Nunca ponha índice nem
  id gerado no valor.
- Nos testes, selecione com `page.getByTestId("...")`, nunca por classe CSS
  ou texto visível.
- **Não renomeie nem remova** um `data-testid` existente sem atualizar, na
  mesma mudança, os testes e os scripts de captura que o usam.
- O atributo não muda o comportamento visual nem funcional do componente.

Se o repositório tiver regra própria de `data-testid` no `CLAUDE.md` ou
`AGENTS.md`, ela prevalece.
