import { useEffect, useMemo, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'

type Requisito = {
  id: string
  nome: string
  comando: string
  instalar: string[] | null
  // Pacote por gerenciador; instala pelo terminal quando `instalar` é nulo.
  pacotes: Record<string, string | null> | null
  ajuda: string
  instalado: boolean
}

type Pack = {
  nome: string
  descricao: string
  requisitos: Requisito[]
  externo: boolean
  id_plugin: string
  marketplace_url: string | null
  ativo_global: boolean
}

const externoVazio = {
  nome: '',
  descricao: '',
  marketplaceNome: '',
  marketplaceUrl: '',
  plugin: '',
}

function AvisoGlobal({ pack, testid }: { pack: Pack; testid: string }) {
  return (
    <p className="aviso" data-testid={testid}>
      ativo em todos os projetos (escopo user). Para ativar só por projeto,
      desative no escopo user:{' '}
      <code>claude plugin disable {pack.id_plugin} --scope user</code>
    </p>
  )
}

type Projeto = {
  caminho: string
  nome: string
  packs_ativos: string[]
  // Instalados neste projeto no perfil selecionado; um pack pode estar ativo
  // no projeto por ter sido instalado em outro perfil.
  instalados: string[]
  // Cópia instalada no projeto diferente da versão do repositório.
  defasados: { pack: string; instalada: string; atual: string }[]
}

export default function TelaPacks({
  perfil,
  aoOcupar,
}: {
  perfil: string
  aoOcupar: (ocupado: boolean) => void
}) {
  const [packs, setPacks] = useState<Pack[]>([])
  const [projetos, setProjetos] = useState<Projeto[]>([])
  const [selecionado, setSelecionado] = useState<string | null>(null)
  // Estado desejado por caminho de projeto; só guarda o que foi alterado.
  const [desejado, setDesejado] = useState<Record<string, boolean>>({})
  const [busca, setBusca] = useState('')
  const [carregando, setCarregando] = useState(true)
  const [ocupado, setOcupado] = useState(false)
  // O App trava o seletor de perfil enquanto um comando roda no perfil atual;
  // ao sair da tela, libera.
  useEffect(() => {
    aoOcupar(ocupado)
    return () => aoOcupar(false)
  }, [ocupado, aoOcupar])
  const [erro, setErro] = useState<string | null>(null)
  const [log, setLog] = useState<string | null>(null)
  const [rodada, setRodada] = useState(0)
  const [novo, setNovo] = useState(externoVazio)
  const [erroExterno, setErroExterno] = useState<string | null>(null)
  const [progresso, setProgresso] = useState<{
    atual: number
    total: number
    nome: string
  } | null>(null)

  // Marcações pendentes, log e erro valem para o perfil em que foram feitos;
  // ao trocar de perfil, são descartados antes de recarregar.
  const [perfilAnterior, setPerfilAnterior] = useState(perfil)
  if (perfil !== perfilAnterior) {
    setPerfilAnterior(perfil)
    setDesejado({})
    setErro(null)
    setLog(null)
    setCarregando(true)
  }

  useEffect(() => {
    let cancelado = false
    Promise.all([
      invoke<Pack[]>('listar_packs', { perfil }),
      invoke<Projeto[]>('listar_projetos', { perfil }),
    ])
      .then(([p, pr]) => {
        if (cancelado) return
        setPacks(p)
        setProjetos(pr)
        setDesejado({})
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

  const pack = packs.find((p) => p.nome === selecionado) ?? null

  // A checkbox segue a instalação no perfil selecionado, não o estado do
  // projeto: o settings.local.json é compartilhado entre perfis, e um projeto
  // ativado por outro perfil precisa poder ser marcado para instalar neste.
  const ativo = (p: Projeto) => pack !== null && p.instalados.includes(pack.nome)
  const marcado = (p: Projeto) => desejado[p.caminho] ?? ativo(p)

  const mudancas = projetos.filter((p) => marcado(p) !== ativo(p))

  // Ativos no projeto que o perfil selecionado não tem instalados.
  const naoInstalados = (p: Projeto) =>
    p.packs_ativos.filter((nome) => !p.instalados.includes(nome))

  const filtrados = useMemo(() => {
    const termo = busca.trim().toLowerCase()
    return projetos.filter((p) => p.nome.toLowerCase().includes(termo))
  }, [projetos, busca])

  // Só altera as marcações pendentes; nada roda até o "Aplicar".
  const marcarFiltrados = (valor: boolean) =>
    setDesejado((d) => {
      const novo = { ...d }
      for (const p of filtrados) novo[p.caminho] = valor
      return novo
    })

  const selecionar = (nome: string) => {
    setSelecionado(nome)
    setDesejado({})
    setLog(null)
  }

  const instalar = async (nomePack: string, id: string) => {
    setOcupado(true)
    setErro(null)
    try {
      const linhas = await invoke<string[]>('instalar_requisito', {
        pack: nomePack,
        id,
      })
      setLog(linhas.join('\n'))
      recarregar()
    } catch (e) {
      setErro(String(e))
    } finally {
      setOcupado(false)
    }
  }

  const aplicar = async () => {
    if (!pack) return
    setOcupado(true)
    setErro(null)
    const linhas: string[] = []
    const total = mudancas.length
    try {
      for (const [i, p] of mudancas.entries()) {
        setProgresso({ atual: i + 1, total, nome: p.nome })
        const comando = marcado(p) ? 'ativar_pack' : 'desativar_pack'
        linhas.push(`# ${p.nome}`)
        linhas.push(
          ...(await invoke<string[]>(comando, {
            perfil,
            pack: pack.nome,
            projeto: p.caminho,
          })),
        )
        // Atualiza o log a cada projeto, para acompanhar sem esperar o fim.
        setLog(linhas.join('\n'))
      }
    } catch (e) {
      setErro(String(e))
    } finally {
      setLog(linhas.join('\n'))
      setProgresso(null)
      setOcupado(false)
      recarregar()
    }
  }

  const comPack = projetos.filter(ativo)
  const defasadosDoPack = comPack.filter((p) =>
    p.defasados.some((d) => d.pack === pack?.nome),
  ).length

  // Atualiza a cópia em cache do pack nos projetos onde ele está instalado no
  // perfil selecionado, ignorando as marcações pendentes.
  const atualizar = async () => {
    if (!pack) return
    setOcupado(true)
    setErro(null)
    const linhas: string[] = []
    const total = comPack.length
    try {
      linhas.push('# marketplace')
      linhas.push(
        ...(await invoke<string[]>('atualizar_marketplace_pack', {
          perfil,
          pack: pack.nome,
        })),
      )
      setLog(linhas.join('\n'))
      for (const [i, p] of comPack.entries()) {
        setProgresso({ atual: i + 1, total, nome: p.nome })
        linhas.push(`# ${p.nome}`)
        linhas.push(
          ...(await invoke<string[]>('atualizar_pack', {
            perfil,
            pack: pack.nome,
            projeto: p.caminho,
          })),
        )
        setLog(linhas.join('\n'))
      }
      linhas.push('Reinicie as sessões do Claude abertas nesses projetos.')
    } catch (e) {
      setErro(String(e))
    } finally {
      setLog(linhas.join('\n'))
      setProgresso(null)
      setOcupado(false)
      recarregar()
    }
  }

  const adicionarExterno = async () => {
    setOcupado(true)
    setErroExterno(null)
    try {
      await invoke('adicionar_pack_externo', {
        entrada: {
          nome: novo.nome.trim(),
          descricao: novo.descricao.trim(),
          marketplace: {
            nome: novo.marketplaceNome.trim(),
            url: novo.marketplaceUrl.trim(),
          },
          plugin: novo.plugin.trim(),
        },
      })
      setNovo(externoVazio)
      recarregar()
    } catch (e) {
      setErroExterno(String(e))
    } finally {
      setOcupado(false)
    }
  }

  const removerExterno = async (nome: string) => {
    if (
      !window.confirm(
        `Remover o cadastro de ${nome}? O plugin não é desinstalado dos projetos.`,
      )
    )
      return
    setOcupado(true)
    setErroExterno(null)
    try {
      await invoke('remover_pack_externo', { nome })
      if (selecionado === nome) setSelecionado(null)
      recarregar()
    } catch (e) {
      setErroExterno(String(e))
    } finally {
      setOcupado(false)
    }
  }

  const campo = (
    chave: keyof typeof externoVazio,
    rotulo: string,
    testid: string,
    placeholder: string,
  ) => (
    <label className="campo">
      {rotulo}
      <input
        className="busca"
        value={novo[chave]}
        placeholder={placeholder}
        disabled={ocupado}
        onChange={(e) => setNovo((n) => ({ ...n, [chave]: e.target.value }))}
        data-testid={testid}
      />
    </label>
  )

  const externos = packs.filter((p) => p.externo)

  const faltando = pack?.requisitos.filter((r) => !r.instalado) ?? []

  return (
    <main className="tela" data-testid="packs-tela-container">
      <header className="cabecalho">
        <h1>Packs</h1>
        <button
          type="button"
          onClick={recarregar}
          disabled={carregando || ocupado}
          data-testid="packs-recarregar-button"
        >
          {carregando ? 'Carregando…' : 'Recarregar'}
        </button>
      </header>
      <p className="detalhe" data-testid="packs-perfil-texto">
        Perfil {perfil}: instala, atualiza e desinstala só nele.
      </p>

      {erro && (
        <p className="erro" role="alert" data-testid="projetos-erro-mensagem">
          {erro}
        </p>
      )}

      <div className="packs" data-testid="packs-lista">
        {packs.map((p) => (
          <section
            key={p.nome}
            className={`pack${p.nome === selecionado ? ' selecionado' : ''}`}
            data-testid={`packs-${p.nome}-card`}
          >
            <button
              type="button"
              className="pack-titulo"
              aria-pressed={p.nome === selecionado}
              onClick={() => selecionar(p.nome)}
              data-testid={`packs-${p.nome}-selecionar-button`}
            >
              {p.nome}
            </button>
            {p.externo && (
              <span
                className="selo"
                data-testid={`packs-${p.nome}-externo-selo`}
              >
                externo · só nesta máquina
              </span>
            )}
            {p.descricao ? (
              <p className="detalhe">{p.descricao}</p>
            ) : (
              <p className="detalhe" data-testid={`packs-${p.nome}-id-texto`}>
                <code>{p.id_plugin}</code>
              </p>
            )}
            {p.ativo_global && (
              <AvisoGlobal pack={p} testid={`packs-${p.nome}-global-aviso`} />
            )}
            <ul className="requisitos">
              {p.requisitos.map((r) => (
                <li
                  key={r.id}
                  className={r.instalado ? 'ok' : 'falta'}
                  data-testid={`packs-${p.nome}-requisito-${r.id}-item`}
                >
                  <span className="marca">{r.instalado ? '✓' : '✗'}</span>{' '}
                  {r.nome}
                  {!r.instalado &&
                    (r.instalar || r.pacotes ? (
                      <>
                        {' '}
                        <button
                          type="button"
                          onClick={() => instalar(p.nome, r.id)}
                          disabled={ocupado}
                          data-testid={`packs-${p.nome}-requisito-${r.id}-instalar-button`}
                        >
                          Instalar
                        </button>
                      </>
                    ) : (
                      <span className="detalhe"> — {r.ajuda}</span>
                    ))}
                </li>
              ))}
            </ul>
          </section>
        ))}
      </div>

      {pack && (
        <section data-testid="projetos-container">
          <h2>Projetos com {pack.nome}</h2>
          {pack.ativo_global && (
            <AvisoGlobal pack={pack} testid="projetos-global-aviso" />
          )}
          <input
            type="search"
            className="busca"
            placeholder="Buscar projeto"
            value={busca}
            onChange={(e) => setBusca(e.target.value)}
            data-testid="projetos-busca-input"
          />
          <div className="acoes-lista">
            <button
              type="button"
              disabled={ocupado || filtrados.length === 0}
              onClick={() => marcarFiltrados(true)}
              data-testid="projetos-marcar-filtrados-button"
            >
              Marcar todos os filtrados ({filtrados.length})
            </button>
            <button
              type="button"
              disabled={ocupado || filtrados.length === 0}
              onClick={() => marcarFiltrados(false)}
              data-testid="projetos-desmarcar-filtrados-button"
            >
              Desmarcar os filtrados
            </button>
          </div>
          <ul className="projetos" data-testid="projetos-lista">
            {filtrados.map((p, n) => (
              <li key={p.caminho} className="projeto">
                <label>
                  <input
                    type="checkbox"
                    checked={marcado(p)}
                    disabled={ocupado}
                    onChange={(e) =>
                      setDesejado((d) => ({
                        ...d,
                        [p.caminho]: e.target.checked,
                      }))
                    }
                    data-testid={`projetos-${n}-checkbox`}
                  />{' '}
                  {p.nome}
                </label>
                <span className="detalhe">{p.packs_ativos.join(', ')}</span>
                {naoInstalados(p).length > 0 && (
                  <span
                    className="aviso"
                    data-testid="projetos-nao-instalado-aviso"
                  >
                    ativo, não instalado neste perfil:{' '}
                    {naoInstalados(p).join(', ')}
                  </span>
                )}
                {p.defasados.length > 0 && (
                  <span
                    className="detalhe"
                    data-testid={`projetos-${n}-defasado-aviso`}
                  >
                    {' '}
                    defasado:{' '}
                    {p.defasados
                      .map((d) => `${d.pack} ${d.instalada} → ${d.atual}`)
                      .join(', ')}
                  </span>
                )}
              </li>
            ))}
          </ul>

          {defasadosDoPack > 0 && (
            <p className="aviso" data-testid="projetos-defasados-aviso">
              {defasadosDoPack} projeto(s) com este pack em versão antiga: use
              Atualizar para trazer a versão do repositório.
            </p>
          )}

          {faltando.length > 0 && (
            <p className="aviso" data-testid="projetos-requisitos-aviso">
              Falta {faltando.map((r) => r.nome).join(', ')}: o pack funciona,
              mas o recurso que depende disso não.
            </p>
          )}

          <div className="acao">
            <span data-testid="projetos-pendentes-texto">
              {mudancas.length} mudança(s) pendente(s)
            </span>
            <button
              type="button"
              onClick={aplicar}
              disabled={ocupado || carregando || mudancas.length === 0}
              data-testid="projetos-aplicar-button"
            >
              {ocupado ? 'Aplicando…' : 'Aplicar'}
            </button>
            <button
              type="button"
              onClick={atualizar}
              disabled={ocupado || carregando || comPack.length === 0}
              title="Traz a versão nova do pack para os projetos onde ele já está ativo. Só atualiza se a version do plugin.json subiu."
              data-testid="projetos-atualizar-button"
            >
              Atualizar ({comPack.length})
            </button>
          </div>
          {progresso && (
            <div className="progresso" data-testid="projetos-progresso-container">
              <progress
                value={progresso.atual - 1}
                max={progresso.total}
                data-testid="projetos-progresso-barra"
              />
              <span data-testid="projetos-progresso-texto">
                {progresso.atual} de {progresso.total}: {progresso.nome}
              </span>
            </div>
          )}
        </section>
      )}

      <section className="externos" data-testid="externos-secao">
        <h2>Packs externos</h2>
        <p className="detalhe">
          Plugins de outros marketplaces. O cadastro fica em
          ~/.config/dotfiles/packs-externos.json, fora do repositório.
        </p>
        <ul className="projetos" data-testid="externos-lista">
          {externos.map((p) => (
            <li
              key={p.nome}
              className="projeto"
              data-testid={`externos-${p.nome}-item`}
            >
              <span>
                {p.nome} <span className="detalhe">({p.id_plugin})</span>
              </span>
              <button
                type="button"
                onClick={() => removerExterno(p.nome)}
                disabled={ocupado}
                data-testid={`externos-${p.nome}-remover-button`}
              >
                Remover cadastro
              </button>
            </li>
          ))}
        </ul>
        <p className="detalhe">
          Remover só apaga o cadastro local; não desinstala o plugin de nenhum
          projeto.
        </p>
        <div className="formulario" data-testid="externos-formulario">
          {campo('nome', 'Nome', 'externos-nome-input', 'work-x')}
          {campo(
            'descricao',
            'Descrição',
            'externos-descricao-input',
            'Para que serve',
          )}
          {campo(
            'marketplaceNome',
            'Nome do marketplace',
            'externos-marketplace-nome-input',
            'empresa-exemplo',
          )}
          {campo(
            'marketplaceUrl',
            'URL do marketplace',
            'externos-marketplace-url-input',
            'https://… ou git@…',
          )}
          {campo('plugin', 'Plugin', 'externos-plugin-input', 'handbook')}
        </div>
        {erroExterno && (
          <p className="erro" role="alert" data-testid="externos-erro-mensagem">
            {erroExterno}
          </p>
        )}
        <div className="acao">
          <button
            type="button"
            onClick={adicionarExterno}
            disabled={ocupado || carregando}
            data-testid="externos-adicionar-button"
          >
            Adicionar
          </button>
        </div>
      </section>

      {log && (
        <pre className="log" data-testid="projetos-log-texto">
          {log}
        </pre>
      )}
    </main>
  )
}
