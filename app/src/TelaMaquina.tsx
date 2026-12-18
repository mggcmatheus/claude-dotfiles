import { useEffect, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'

type Modo = 'app' | 'terminal'

type Acao = {
  id: string
  rotulo: string
  modo: Modo
  confirmar: boolean
}

type Checagem = {
  id: string
  nome: string
  status: 'ok' | 'falta'
  detalhe: string
  obrigatorio: boolean
  grupo: 'base' | 'packs' | 'skills'
  acoes: Acao[]
}

type Resultado = {
  modo: Modo
  log: string[]
}

type Executando = { item: string; acao: string }

export default function TelaMaquina() {
  const [checagens, setChecagens] = useState<Checagem[]>([])
  const [carregando, setCarregando] = useState(true)
  const [erro, setErro] = useState<string | null>(null)
  const [executando, setExecutando] = useState<Executando | null>(null)
  const [log, setLog] = useState<string | null>(null)
  const [aguardaTerminal, setAguardaTerminal] = useState(false)

  // Cada clique em "Checar de novo" incrementa a rodada e refaz a checagem.
  const [rodada, setRodada] = useState(0)

  useEffect(() => {
    let cancelado = false
    invoke<Checagem[]>('checar_maquina')
      .then((resultado) => {
        if (cancelado) return
        setChecagens(resultado)
        setErro(null)
      })
      .catch((e: unknown) => {
        if (!cancelado) setErro(String(e))
      })
      .finally(() => {
        if (!cancelado) setCarregando(false)
      })
    return () => {
      cancelado = true
    }
  }, [rodada])

  const checar = () => {
    setCarregando(true)
    setAguardaTerminal(false)
    setRodada((r) => r + 1)
  }

  const executar = async (item: Checagem, acao: Acao) => {
    if (
      acao.confirmar &&
      !window.confirm(`${acao.rotulo}: ${item.nome}. Confirmar?`)
    ) {
      return
    }
    setExecutando({ item: item.id, acao: acao.id })
    setErro(null)
    setLog(null)
    setAguardaTerminal(false)
    try {
      const resultado = await invoke<Resultado>('executar_acao', {
        item: item.id,
        acao: acao.id,
      })
      setLog(resultado.log.join('\n'))
      if (resultado.modo === 'terminal') {
        setAguardaTerminal(true)
      } else {
        checar()
      }
    } catch (e) {
      setErro(String(e))
    } finally {
      setExecutando(null)
    }
  }

  const base = checagens.filter((c) => c.grupo === 'base')
  const packs = checagens.filter((c) => c.grupo === 'packs')
  const skills = checagens.filter((c) => c.grupo === 'skills')
  const faltando = base.filter((c) => c.status === 'falta').length
  const ocupado = carregando || executando !== null

  return (
    <main className="tela" data-testid="maquina-tela-container">
      <header className="cabecalho">
        <h1>Máquina</h1>
        <button
          type="button"
          onClick={checar}
          disabled={ocupado}
          data-testid="maquina-checar-button"
        >
          {carregando ? 'Checando…' : 'Checar de novo'}
        </button>
      </header>

      {erro && (
        <p className="erro" role="alert" data-testid="maquina-erro-mensagem">
          {erro}
        </p>
      )}

      {!carregando && !erro && (
        <p className="resumo" data-testid="maquina-resumo-texto">
          {faltando === 0
            ? 'Tudo que a base precisa está pronto.'
            : `Faltam ${faltando} pré-requisito(s) da base.`}
        </p>
      )}

      {aguardaTerminal && (
        <p className="aviso" data-testid="maquina-terminal-aviso">
          Conclua no terminal e clique em Checar de novo.
        </p>
      )}

      {log && (
        <pre className="log" data-testid="maquina-log-texto">
          {log}
        </pre>
      )}

      <Lista
        titulo="Base"
        itens={base}
        testid="maquina-base-lista"
        ocupado={ocupado}
        executando={executando}
        onAcao={executar}
      />
      <Lista
        titulo="Packs (opcional)"
        itens={packs}
        testid="maquina-packs-lista"
        ocupado={ocupado}
        executando={executando}
        onAcao={executar}
      />
      <Lista
        titulo="Skills de terceiros"
        itens={skills}
        testid="maquina-skills-lista"
        ocupado={ocupado}
        executando={executando}
        onAcao={executar}
      />
    </main>
  )
}

function Lista({
  titulo,
  itens,
  testid,
  ocupado,
  executando,
  onAcao,
}: {
  titulo: string
  itens: Checagem[]
  testid: string
  ocupado: boolean
  executando: Executando | null
  onAcao: (item: Checagem, acao: Acao) => void
}) {
  if (itens.length === 0) return null
  return (
    <section data-testid={testid}>
      <h2>{titulo}</h2>
      <ul className="checagens">
        {itens.map((c) => (
          <li
            key={c.id}
            className={`checagem ${c.status}`}
            data-testid={`maquina-${c.id}-item`}
            data-status={c.status}
          >
            <span className="marca" aria-hidden="true">
              {c.status === 'ok' ? '✓' : '✗'}
            </span>
            <span className="nome">
              {executando?.item === c.id ? 'executando…' : c.nome}
            </span>
            <span className="detalhe">{c.detalhe}</span>
            <span className="checagem-acoes">
              {c.acoes.map((a) => (
                <button
                  key={a.id}
                  type="button"
                  onClick={() => onAcao(c, a)}
                  disabled={ocupado}
                  data-testid={`maquina-${c.id}-${a.id}-button`}
                >
                  {a.rotulo}
                </button>
              ))}
            </span>
          </li>
        ))}
      </ul>
    </section>
  )
}
