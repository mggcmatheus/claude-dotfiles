import { useEffect, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'

type Link = {
  origem: string
  destino: string
  estado: 'ok' | 'falta' | 'outro' | 'arquivo'
  aponta_para: string | null
}

type Diferenca = {
  caminho: string
  repositorio?: unknown
  maquina?: unknown
  remover: boolean
}

type EstadoBase = {
  links: Link[]
  diferencas: Diferenca[]
  dotfiles_existe: boolean
}

// O serde serializa None como null; ausente e null aparecem como "—".
const valor = (v: unknown) =>
  v === null || v === undefined ? '—' : JSON.stringify(v)

export default function TelaBase({
  perfil,
  aoOcupar,
}: {
  perfil: string
  aoOcupar: (ocupado: boolean) => void
}) {
  const [estado, setEstado] = useState<EstadoBase | null>(null)
  const [carregando, setCarregando] = useState(true)
  const [ocupado, setOcupado] = useState(false)
  // Mesmo contrato da TelaPacks: trava o seletor de perfil durante o comando.
  useEffect(() => {
    aoOcupar(ocupado)
    return () => aoOcupar(false)
  }, [ocupado, aoOcupar])
  const [erro, setErro] = useState<string | null>(null)
  const [log, setLog] = useState<string | null>(null)

  // Incrementar a rodada refaz a leitura do estado.
  const [rodada, setRodada] = useState(0)

  // Ao trocar de perfil, descarta o que era do perfil anterior durante a
  // renderização, para não mostrar links e log da outra pasta enquanto carrega.
  const [perfilAnterior, setPerfilAnterior] = useState(perfil)
  if (perfil !== perfilAnterior) {
    setPerfilAnterior(perfil)
    setEstado(null)
    setErro(null)
    setLog(null)
    setCarregando(true)
  }

  useEffect(() => {
    let cancelado = false
    invoke<EstadoBase>('estado_base', { perfil })
      .then((resultado) => {
        if (cancelado) return
        setEstado(resultado)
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
  }, [rodada, perfil])

  const recarregar = () => {
    setCarregando(true)
    setRodada((r) => r + 1)
  }

  const executar = async (acao: () => Promise<void>) => {
    setOcupado(true)
    setErro(null)
    try {
      await acao()
    } catch (e) {
      setErro(String(e))
    } finally {
      setOcupado(false)
    }
  }

  const login = () => executar(() => invoke('abrir_login_github'))

  const clonar = () =>
    executar(async () => {
      setLog(await invoke<string>('clonar_dotfiles'))
      recarregar()
    })

  const aplicar = () =>
    executar(async () => {
      const linhas = await invoke<string[]>('aplicar_base', { perfil })
      setLog(linhas.join('\n'))
      recarregar()
    })

  return (
    <main className="tela" data-testid="base-tela-container">
      <header className="cabecalho">
        <h1>Base</h1>
        <button
          type="button"
          onClick={recarregar}
          disabled={carregando || ocupado}
          data-testid="base-checar-button"
        >
          {carregando ? 'Checando…' : 'Checar de novo'}
        </button>
      </header>
      <p className="detalhe" data-testid="base-perfil-texto">
        Perfil {perfil} (~/.{perfil})
      </p>

      {erro && (
        <p className="erro" role="alert" data-testid="base-erro-mensagem">
          {erro}
        </p>
      )}

      {estado && !estado.dotfiles_existe && (
        <section data-testid="base-ponto-partida">
          <h2>Ponto de partida</h2>
          <ol className="passos">
            <li>
              <button
                type="button"
                onClick={login}
                disabled={ocupado}
                data-testid="base-login-button"
              >
                Fazer login no GitHub
              </button>{' '}
              abre um terminal com <code>gh auth login</code>
            </li>
            <li>
              <button
                type="button"
                onClick={clonar}
                disabled={ocupado}
                data-testid="base-clonar-button"
              >
                Clonar ~/dotfiles
              </button>
            </li>
          </ol>
        </section>
      )}

      {estado && estado.dotfiles_existe && (
        <>
          <section data-testid="base-links-lista">
            <h2>Links</h2>
            <table className="tabela">
              <thead>
                <tr>
                  <th>Destino</th>
                  <th>Estado</th>
                  <th>Detalhe</th>
                </tr>
              </thead>
              <tbody>
                {estado.links.map((l, n) => (
                  <tr
                    key={l.destino}
                    className={`link ${l.estado}`}
                    data-testid={`base-link-${n}-item`}
                    data-estado={l.estado}
                  >
                    <td className="detalhe">{l.destino}</td>
                    <td className="estado">{l.estado}</td>
                    <td className="detalhe">
                      {l.estado === 'outro' ? `→ ${l.aponta_para}` : ''}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </section>

          <section data-testid="base-settings-diff">
            <h2>Diferenças do settings.json</h2>
            {estado.diferencas.length === 0 ? (
              <p>settings.json igual ao do repositório.</p>
            ) : (
              <table className="tabela">
                <thead>
                  <tr>
                    <th>Caminho</th>
                    <th>Repositório</th>
                    <th>Máquina</th>
                  </tr>
                </thead>
                <tbody>
                  {estado.diferencas.map((d) => (
                    <tr
                      key={d.caminho}
                      data-testid={`base-settings-diff-${d.remover ? 'remover' : 'linha'}`}
                    >
                      <td>
                        {d.caminho}
                        {d.remover && ' (será removida)'}
                      </td>
                      <td className="detalhe">{valor(d.repositorio)}</td>
                      <td className="detalhe">{valor(d.maquina)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            )}
          </section>

          <div className="acao">
            <button
              type="button"
              onClick={aplicar}
              disabled={ocupado || carregando}
              data-testid="base-aplicar-button"
            >
              {ocupado ? 'Aplicando…' : 'Aplicar base'}
            </button>
            <span className="detalhe">
              links e settings; o que for substituído vai para{' '}
              {`~/.${perfil}/backups/`}
            </span>
          </div>
        </>
      )}

      {log && (
        <pre className="log" data-testid="base-log-texto">
          {log}
        </pre>
      )}
    </main>
  )
}
