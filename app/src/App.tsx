import { useEffect, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import TelaMaquina from './TelaMaquina.tsx'
import TelaBase from './TelaBase.tsx'
import TelaPacks from './TelaPacks.tsx'
import TelaPerfis, { type Perfil } from './TelaPerfis.tsx'

type Tela = 'maquina' | 'base' | 'packs' | 'perfis'

function App() {
  const [tela, setTela] = useState<Tela>('maquina')
  const [perfil, setPerfil] = useState<string | null>(null)
  const [perfis, setPerfis] = useState<Perfil[]>([])
  const [erro, setErro] = useState<string | null>(null)
  // Base ou Packs rodando um comando: trocar de perfil no meio mostraria o
  // resultado no perfil errado.
  const [ocupado, setOcupado] = useState(false)
  // Incrementar a rodada relê a lista de perfis.
  const [rodadaPerfis, setRodadaPerfis] = useState(0)

  useEffect(() => {
    let cancelado = false
    invoke<string>('perfil_inicial')
      .then((nome) => {
        if (!cancelado) setPerfil(nome)
      })
      .catch((e: unknown) => {
        if (!cancelado) setErro(String(e))
      })
    return () => {
      cancelado = true
    }
  }, [])

  useEffect(() => {
    let cancelado = false
    invoke<Perfil[]>('listar_perfis')
      .then((lista) => {
        if (cancelado) return
        setPerfis(lista)
        setErro(null)
      })
      .catch((e: unknown) => {
        if (!cancelado) setErro(String(e))
      })
    return () => {
      cancelado = true
    }
  }, [rodadaPerfis])

  const recarregarPerfis = () => setRodadaPerfis((r) => r + 1)

  return (
    <>
      <nav className="navegacao" data-testid="nav-container">
        <button
          type="button"
          aria-pressed={tela === 'maquina'}
          onClick={() => setTela('maquina')}
          data-testid="nav-maquina-button"
        >
          Máquina
        </button>
        <button
          type="button"
          aria-pressed={tela === 'base'}
          onClick={() => setTela('base')}
          data-testid="nav-base-button"
        >
          Base
        </button>
        <button
          type="button"
          aria-pressed={tela === 'packs'}
          onClick={() => setTela('packs')}
          data-testid="nav-packs-button"
        >
          Packs
        </button>
        <button
          type="button"
          aria-pressed={tela === 'perfis'}
          onClick={() => setTela('perfis')}
          data-testid="nav-perfis-button"
        >
          Perfis
        </button>
        <select
          className="perfil-seletor"
          aria-label="Perfil"
          value={perfil ?? ''}
          disabled={perfil === null || ocupado}
          onChange={(e) => setPerfil(e.target.value)}
          data-testid="perfil-seletor-select"
        >
          {perfis.map((p) => (
            <option key={p.nome} value={p.nome}>
              {p.nome} ({p.email ?? 'sem login'})
            </option>
          ))}
        </select>
      </nav>
      {erro && (
        <p className="erro tela" role="alert" data-testid="perfil-erro-mensagem">
          {erro}
        </p>
      )}
      {tela === 'maquina' && <TelaMaquina />}
      {tela === 'base' && perfil !== null && (
        <TelaBase perfil={perfil} aoOcupar={setOcupado} />
      )}
      {tela === 'packs' && perfil !== null && (
        <TelaPacks perfil={perfil} aoOcupar={setOcupado} />
      )}
      {tela === 'perfis' && (
        <TelaPerfis
          perfis={perfis}
          perfil={perfil}
          aoMudar={recarregarPerfis}
          aoSelecionar={setPerfil}
        />
      )}
    </>
  )
}

export default App
