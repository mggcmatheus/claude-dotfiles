import { useState } from 'react'
import { invoke } from '@tauri-apps/api/core'

export type Perfil = {
  nome: string
  pasta: string
  email: string | null
  padrao: boolean
  // Linha para o shell; nula no perfil padrão, que não precisa de alias.
  alias: string | null
}

type CriacaoPerfil = {
  perfil: Perfil
  log: string[]
}

type Props = {
  perfis: Perfil[]
  perfil: string | null
  aoMudar: () => void
  aoSelecionar: (nome: string) => void
}

export default function TelaPerfis({
  perfis,
  perfil,
  aoMudar,
  aoSelecionar,
}: Props) {
  const [nome, setNome] = useState('')
  const [ocupado, setOcupado] = useState(false)
  const [erro, setErro] = useState<string | null>(null)
  const [log, setLog] = useState<string | null>(null)
  const [criado, setCriado] = useState<Perfil | null>(null)
  // Guarda a linha copiada junto da mensagem, para a mensagem sumir quando o
  // perfil selecionado (e com ele o alias) muda.
  const [copia, setCopia] = useState<{
    alias: string
    mensagem: string
  } | null>(null)

  // O perfil recém-criado pode ainda não ter chegado na lista recarregada.
  const atual =
    perfis.find((p) => p.nome === perfil) ??
    (criado && criado.nome === perfil ? criado : null)

  const nomeLimpo = nome.trim()
  const nomeEmUso = perfis.some((p) => p.nome === `claude-${nomeLimpo}`)
  const previa = nomeLimpo || '<nome>'

  const login = async () => {
    if (!atual) return
    setOcupado(true)
    setErro(null)
    try {
      await invoke('abrir_login_perfil', { perfil: atual.nome })
    } catch (e) {
      setErro(String(e))
    } finally {
      setOcupado(false)
    }
  }

  const copiar = async (alias: string) => {
    try {
      await navigator.clipboard.writeText(alias)
      setCopia({ alias, mensagem: 'copiado' })
    } catch {
      // A área de transferência pode falhar no WebKitGTK; o campo ao lado
      // continua selecionável para copiar à mão.
      setCopia({
        alias,
        mensagem: 'Não deu para copiar: selecione a linha no campo e copie.',
      })
    }
  }

  const criar = async () => {
    setOcupado(true)
    setErro(null)
    setLog(null)
    try {
      const resultado = await invoke<CriacaoPerfil>('criar_perfil', {
        nome: nomeLimpo,
      })
      setLog(resultado.log.join('\n'))
      setCriado(resultado.perfil)
      setNome('')
      aoMudar()
      aoSelecionar(resultado.perfil.nome)
    } catch (e) {
      setErro(String(e))
    } finally {
      setOcupado(false)
    }
  }

  return (
    <main className="tela" data-testid="perfis-tela-container">
      <header className="cabecalho">
        <h1>Perfis</h1>
        <button
          type="button"
          onClick={aoMudar}
          disabled={ocupado}
          data-testid="perfis-recarregar-button"
        >
          Recarregar
        </button>
      </header>
      <p className="detalhe">
        Um perfil é uma pasta de configuração do Claude Code, uma por conta. O
        perfil escolhido no seletor vale para as telas Base e Packs.
      </p>

      <ul className="projetos" data-testid="perfis-lista">
        {perfis.map((p) => (
          <li
            key={p.nome}
            className="projeto"
            data-testid="perfis-item-card"
            data-selecionado={p.nome === perfil}
          >
            <span>
              {p.nome === perfil ? <strong>{p.nome}</strong> : p.nome}{' '}
              <span className="detalhe">{p.pasta}</span>
            </span>
            <span>
              {p.email ?? <span className="detalhe">sem login</span>}
              {p.nome === perfil && <span className="selo">selecionado</span>}
            </span>
          </li>
        ))}
      </ul>

      {atual && (
        <section data-testid="perfis-selecionado-secao">
          <h2>Perfil {atual.nome}</h2>
          <div className="acao">
            <button
              type="button"
              onClick={login}
              disabled={ocupado}
              data-testid="perfis-login-button"
            >
              Fazer login neste perfil
            </button>
            <span className="detalhe">
              abre um terminal com o Claude Code nesse perfil
            </span>
          </div>
          {atual.alias && (
            <>
              <p className="detalhe">
                O app não edita o shell: cole a linha abaixo no ~/.zshrc para
                abrir este perfil pelo terminal.
              </p>
              <div className="acao">
                <input
                  className="busca"
                  readOnly
                  value={atual.alias}
                  onFocus={(e) => e.target.select()}
                  aria-label="Linha do alias"
                  data-testid="perfis-alias-input"
                />
                <button
                  type="button"
                  onClick={() => atual.alias && copiar(atual.alias)}
                  data-testid="perfis-alias-copiar-button"
                >
                  Copiar
                </button>
              </div>
              {copia && copia.alias === atual.alias && (
                <p className="detalhe" data-testid="perfis-alias-copia-texto">
                  {copia.mensagem}
                </p>
              )}
            </>
          )}
        </section>
      )}

      <section data-testid="perfis-criar-secao">
        <h2>Criar perfil</h2>
        <div className="formulario" data-testid="perfis-criar-formulario">
          <label className="campo">
            Nome
            <input
              className="busca"
              value={nome}
              placeholder="freela"
              disabled={ocupado}
              onChange={(e) => setNome(e.target.value)}
              data-testid="perfis-nome-input"
            />
          </label>
        </div>
        <p
          className={nomeEmUso ? 'aviso' : 'detalhe'}
          data-testid="perfis-nome-previa-texto"
        >
          {nomeEmUso
            ? `claude-${nomeLimpo} já existe`
            : `cria ~/.claude-${previa}, comando claude-${previa}`}
        </p>
        <div className="acao">
          <button
            type="button"
            onClick={criar}
            disabled={ocupado || nomeLimpo === '' || nomeEmUso}
            data-testid="perfis-criar-button"
          >
            {ocupado ? 'Criando…' : 'Criar perfil'}
          </button>
        </div>
        <p className="detalhe" data-testid="perfis-hud-dica-texto">
          Depois de criar e fazer login, rode <code>/claude-hud:setup</code>{' '}
          dentro do perfil para ter a status line.
        </p>
      </section>

      {erro && (
        <p className="erro" role="alert" data-testid="perfis-erro-mensagem">
          {erro}
        </p>
      )}

      {log && (
        <pre className="log" data-testid="perfis-log-texto">
          {log}
        </pre>
      )}
    </main>
  )
}
