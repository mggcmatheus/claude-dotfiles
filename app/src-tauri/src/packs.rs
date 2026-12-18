//! Packs (plugins do marketplace local e externos) e projetos onde eles ficam ativos.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::externos::{self, PackExterno};
use crate::maquina::localizar;
use crate::perfis::{self, Perfil};

const MARKETPLACE: &str = "dotfiles";

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct Requisito {
    pub id: String,
    pub nome: String,
    pub comando: String,
    /// argv rodado no app; tem prioridade sobre `pacotes`.
    #[serde(default)]
    pub instalar: Option<Vec<String>>,
    #[serde(default)]
    pub atualizar: Option<Vec<String>>,
    /// Nome do pacote por gerenciador, instalado pelo terminal (pede sudo).
    #[serde(default)]
    pub pacotes: Option<Pacotes>,
    pub ajuda: String,
    /// Id do pacote no NuGet, para ferramentas instaladas com `dotnet tool`:
    /// a tela Máquina compara a versão instalada com a última publicada.
    #[serde(default)]
    pub versao_nuget: Option<String>,
    #[serde(default)]
    pub instalado: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct Pacotes {
    #[serde(default)]
    pub pacman: Option<String>,
    #[serde(default)]
    pub apt: Option<String>,
    #[serde(default)]
    pub dnf: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Pack {
    pub nome: String,
    pub descricao: String,
    pub requisitos: Vec<Requisito>,
    pub externo: bool,
    pub id_plugin: String,
    pub marketplace_url: Option<String>,
    /// Ativo no escopo user: vale para todos os projetos, ignorando o local.
    pub ativo_global: bool,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Projeto {
    pub caminho: PathBuf,
    pub nome: String,
    pub packs_ativos: Vec<String>,
    /// Packs instalados neste projeto no perfil selecionado (escopo local).
    /// Um pack ativo pode faltar aqui quando foi outro perfil que o instalou.
    pub instalados: Vec<String>,
    /// Packs internos cuja cópia instalada no projeto difere do repositório.
    pub defasados: Vec<PackDefasado>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct PackDefasado {
    pub pack: String,
    pub instalada: String,
    pub atual: String,
}

#[derive(Deserialize)]
struct Marketplace {
    plugins: Vec<PluginMarketplace>,
}

#[derive(Deserialize)]
struct PluginMarketplace {
    name: String,
    #[serde(default)]
    description: String,
    source: String,
}

#[derive(Deserialize)]
struct ArquivoRequisitos {
    requisitos: Vec<Requisito>,
}

fn ler_marketplace(dotfiles: &Path) -> Result<Vec<PluginMarketplace>, String> {
    let caminho = dotfiles.join(".claude-plugin/marketplace.json");
    let texto = fs::read_to_string(&caminho).map_err(|e| format!("{}: {e}", caminho.display()))?;
    let marketplace: Marketplace =
        serde_json::from_str(&texto).map_err(|e| format!("{}: {e}", caminho.display()))?;
    Ok(marketplace.plugins)
}

fn ler_requisitos(dotfiles: &Path, source: &str) -> Result<Vec<Requisito>, String> {
    let caminho = dotfiles.join(source).join("requisitos.json");
    match fs::read_to_string(&caminho) {
        Ok(texto) => serde_json::from_str::<ArquivoRequisitos>(&texto)
            .map(|a| a.requisitos)
            .map_err(|e| format!("{}: {e}", caminho.display())),
        // O arquivo é opcional: pack sem pré-requisitos.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(vec![]),
        Err(e) => Err(format!("{}: {e}", caminho.display())),
    }
}

pub fn nomes_internos(dotfiles: &Path) -> Result<Vec<String>, String> {
    Ok(ler_marketplace(dotfiles)?
        .into_iter()
        .map(|p| p.name)
        .collect())
}

/// Ids de plugin com `true` em `enabledPlugins`; arquivo ausente ou inválido = nenhum.
fn plugins_ativos(settings: &Path) -> Vec<String> {
    let Some(valor) = fs::read_to_string(settings)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
    else {
        return vec![];
    };
    valor
        .get("enabledPlugins")
        .and_then(Value::as_object)
        .map(|mapa| {
            mapa.iter()
                .filter(|(_, v)| v.as_bool() == Some(true))
                .map(|(k, _)| k.clone())
                .collect()
        })
        .unwrap_or_default()
}

/// Variante testável: `achar` decide se o comando do requisito existe;
/// `settings_user` é o settings.json do escopo user.
pub(crate) fn listar_packs_com(
    dotfiles: &Path,
    arquivo_externos: &Path,
    settings_user: &Path,
    achar: impl Fn(&str) -> Option<PathBuf>,
) -> Result<Vec<Pack>, String> {
    let globais = plugins_ativos(settings_user);
    let mut packs = ler_marketplace(dotfiles)?
        .into_iter()
        .map(|plugin| {
            let mut requisitos = ler_requisitos(dotfiles, &plugin.source)?;
            for r in &mut requisitos {
                r.instalado = achar(&r.comando).is_some();
            }
            let id_plugin = format!("{}@{MARKETPLACE}", plugin.name);
            Ok(Pack {
                ativo_global: globais.contains(&id_plugin),
                nome: plugin.name,
                descricao: plugin.description,
                requisitos,
                externo: false,
                id_plugin,
                marketplace_url: None,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    packs.extend(externos::listar(arquivo_externos)?.into_iter().map(|e| {
        let id_plugin = e.id_plugin();
        Pack {
            ativo_global: globais.contains(&id_plugin),
            nome: e.nome,
            descricao: e.descricao,
            requisitos: vec![],
            externo: true,
            id_plugin,
            marketplace_url: Some(e.marketplace.url),
        }
    }));
    Ok(packs)
}

pub fn listar_packs(dotfiles: &Path, home: &Path, perfil: &Perfil) -> Result<Vec<Pack>, String> {
    listar_packs_com(
        dotfiles,
        &externos::caminho(home),
        &perfil.pasta.join("settings.json"),
        |comando| localizar(comando, home),
    )
}

/// Mapa id_plugin → nome do pack, usado para ler os packs ativos dos projetos.
pub fn mapa_ids(packs: &[Pack]) -> HashMap<String, String> {
    packs
        .iter()
        .map(|p| (p.id_plugin.clone(), p.nome.clone()))
        .collect()
}

/// Versões para detectar pack defasado: a que cada projeto tem instalada e a
/// do `plugin.json` no repositório.
#[derive(Debug, Default)]
pub struct Versoes {
    /// (id do plugin, caminho do projeto) → versão instalada no escopo local.
    instaladas: HashMap<(String, String), String>,
    /// id do plugin → versão no repositório; só packs internos, porque o
    /// externo não tem cópia local para comparar.
    atuais: HashMap<String, String>,
}

fn versao_do_manifesto(pasta: &Path) -> Option<String> {
    let texto = fs::read_to_string(pasta.join(".claude-plugin/plugin.json")).ok()?;
    let valor: Value = serde_json::from_str(&texto).ok()?;
    valor.get("version")?.as_str().map(str::to_string)
}

/// `instalados` é o `installed_plugins.json` do Claude Code. Arquivo ausente
/// ou inválido = nenhuma versão conhecida, e nenhum projeto aparece defasado.
pub fn ler_versoes(dotfiles: &Path, instalados: &Path) -> Versoes {
    let mut versoes = Versoes::default();
    for plugin in ler_marketplace(dotfiles).unwrap_or_default() {
        if let Some(versao) = versao_do_manifesto(&dotfiles.join(&plugin.source)) {
            versoes
                .atuais
                .insert(format!("{}@{MARKETPLACE}", plugin.name), versao);
        }
    }
    let Some(valor) = fs::read_to_string(instalados)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
    else {
        return versoes;
    };
    let Some(plugins) = valor.get("plugins").and_then(Value::as_object) else {
        return versoes;
    };
    for (id, entradas) in plugins {
        for entrada in entradas.as_array().into_iter().flatten() {
            if entrada.get("scope").and_then(Value::as_str) != Some("local") {
                continue;
            }
            let caminho = entrada.get("projectPath").and_then(Value::as_str);
            let versao = entrada.get("version").and_then(Value::as_str);
            if let (Some(caminho), Some(versao)) = (caminho, versao) {
                versoes
                    .instaladas
                    .insert((id.clone(), caminho.to_string()), versao.to_string());
            }
        }
    }
    versoes
}

fn defasados(
    projeto: &Path,
    ids: &HashMap<String, String>,
    versoes: &Versoes,
) -> Vec<PackDefasado> {
    let caminho = projeto.to_string_lossy().into_owned();
    let mut lista: Vec<PackDefasado> = ids
        .iter()
        .filter_map(|(id, nome)| {
            let instalada = versoes.instaladas.get(&(id.clone(), caminho.clone()))?;
            let atual = versoes.atuais.get(id)?;
            (instalada != atual).then(|| PackDefasado {
                pack: nome.clone(),
                instalada: instalada.clone(),
                atual: atual.clone(),
            })
        })
        .collect();
    lista.sort_by(|a, b| a.pack.cmp(&b.pack));
    lista
}

fn instalados(projeto: &Path, ids: &HashMap<String, String>, versoes: &Versoes) -> Vec<String> {
    let caminho = projeto.to_string_lossy().into_owned();
    let mut lista: Vec<String> = ids
        .iter()
        .filter(|(id, _)| {
            versoes
                .instaladas
                .contains_key(&((*id).clone(), caminho.clone()))
        })
        .map(|(_, nome)| nome.clone())
        .collect();
    lista.sort();
    lista
}

const IGNORADAS: [&str; 6] = ["node_modules", "target", "Library", "dist", "bin", "obj"];
// Repositórios de trabalho ficam agrupados por time e sistema em até 6 níveis
// abaixo de ~/dev. A busca não desce em repositório nem nas pastas ignoradas,
// então o custo de ir fundo é pequeno.
const PROFUNDIDADE: usize = 6;

fn packs_ativos(projeto: &Path, ids: &HashMap<String, String>) -> Vec<String> {
    // Plugins que não correspondem a nenhum pack conhecido são ignorados.
    let mut ativos: Vec<String> = plugins_ativos(&projeto.join(".claude/settings.local.json"))
        .iter()
        .filter_map(|id| ids.get(id).cloned())
        .collect();
    ativos.sort();
    ativos
}

fn procurar(
    raiz: &Path,
    pasta: &Path,
    profundidade: usize,
    ids: &HashMap<String, String>,
    versoes: &Versoes,
    achados: &mut Vec<Projeto>,
) {
    let Ok(entradas) = fs::read_dir(pasta) else {
        return;
    };
    for entrada in entradas.filter_map(Result::ok) {
        let caminho = entrada.path();
        let nome = entrada.file_name().to_string_lossy().into_owned();
        if nome.starts_with('.') || IGNORADAS.contains(&nome.as_str()) || !caminho.is_dir() {
            continue;
        }
        // `.git` pode ser arquivo em worktrees e submódulos.
        if caminho.join(".git").exists() {
            let relativo = caminho.strip_prefix(raiz).unwrap_or(&caminho);
            achados.push(Projeto {
                nome: relativo.to_string_lossy().into_owned(),
                packs_ativos: packs_ativos(&caminho, ids),
                instalados: instalados(&caminho, ids, versoes),
                defasados: defasados(&caminho, ids, versoes),
                caminho,
            });
        } else if profundidade < PROFUNDIDADE {
            procurar(raiz, &caminho, profundidade + 1, ids, versoes, achados);
        }
    }
}

pub fn listar_projetos(
    raiz: &Path,
    ids: &HashMap<String, String>,
    versoes: &Versoes,
) -> Vec<Projeto> {
    let mut achados = Vec::new();
    procurar(raiz, raiz, 1, ids, versoes, &mut achados);
    achados.sort_by(|a, b| a.nome.cmp(&b.nome));
    achados
}

/// Pack alvo de ativação: interno (marketplace dotfiles) ou externo.
#[derive(Debug)]
pub enum Alvo {
    Interno(String),
    Externo(PackExterno),
}

impl Alvo {
    fn id_plugin(&self) -> String {
        match self {
            Alvo::Interno(nome) => format!("{nome}@{MARKETPLACE}"),
            Alvo::Externo(e) => e.id_plugin(),
        }
    }
}

fn resolver_alvo(dotfiles: &Path, arquivo_externos: &Path, pack: &str) -> Result<Alvo, String> {
    if nomes_internos(dotfiles)?.iter().any(|n| n == pack) {
        return Ok(Alvo::Interno(pack.to_string()));
    }
    externos::listar(arquivo_externos)?
        .into_iter()
        .find(|e| e.nome == pack)
        .map(Alvo::Externo)
        .ok_or_else(|| format!("pack desconhecido: {pack}"))
}

/// Os argumentos vêm da interface como texto livre; nada roda antes daqui.
pub fn validar(
    dotfiles: &Path,
    arquivo_externos: &Path,
    raiz: &Path,
    pack: &str,
    projeto: &str,
) -> Result<Alvo, String> {
    let alvo = resolver_alvo(dotfiles, arquivo_externos, pack)?;
    let raiz = raiz
        .canonicalize()
        .map_err(|e| format!("{}: {e}", raiz.display()))?;
    // canonicalize resolve ".." e symlinks antes da comparação.
    let caminho = Path::new(projeto)
        .canonicalize()
        .map_err(|e| format!("projeto inválido {projeto}: {e}"))?;
    if caminho == raiz || !caminho.starts_with(&raiz) {
        return Err(format!(
            "projeto fora de {}: {}",
            raiz.display(),
            caminho.display()
        ));
    }
    if !caminho.join(".git").exists() {
        return Err(format!("não é repositório git: {}", caminho.display()));
    }
    Ok(alvo)
}

/// Roda o comando e devolve stdout+stderr em linhas; erro se sair com falha.
pub(crate) fn rodar(
    executavel: &Path,
    args: &[&str],
    pasta: Option<&Path>,
) -> Result<Vec<String>, String> {
    let mut comando = Command::new(executavel);
    comando.args(args);
    if let Some(pasta) = pasta {
        comando.current_dir(pasta);
    }
    rodar_comando(
        comando,
        format!("{} {}", executavel.display(), args.join(" ")),
    )
}

/// Executa o comando já montado; `descricao` vira a primeira linha do log
/// (`$ descricao`).
pub(crate) fn rodar_comando(
    mut comando: Command,
    descricao: String,
) -> Result<Vec<String>, String> {
    let saida = comando
        .output()
        .map_err(|e| format!("{}: {e}", Path::new(comando.get_program()).display()))?;
    let mut linhas = vec![format!("$ {descricao}")];
    for texto in [&saida.stdout, &saida.stderr] {
        linhas.extend(
            String::from_utf8_lossy(texto)
                .lines()
                .map(sem_cores)
                .map(|l| l.trim_end().to_string())
                .filter(|l| !l.is_empty()),
        );
    }
    if saida.status.success() {
        Ok(linhas)
    } else {
        Err(linhas.join("\n"))
    }
}

/// Remove as sequências de cor do terminal (`ESC [ ... letra`), que os
/// instaladores imprimem mesmo sem TTY e viram lixo no log da interface.
pub(crate) fn sem_cores(linha: &str) -> String {
    let mut resultado = String::with_capacity(linha.len());
    let mut caracteres = linha.chars();
    while let Some(c) = caracteres.next() {
        if c == '\u{1b}' {
            // Pula o "[" e os parâmetros até a letra que fecha a sequência.
            for c in caracteres.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            resultado.push(c);
        }
    }
    resultado
}

/// Comando `claude` com o ambiente do perfil. No padrão a variável é removida
/// porque o app pode ter herdado o `CLAUDE_CONFIG_DIR` de outro perfil.
fn comando_no_perfil(executavel: &Path, perfil: &Perfil) -> Command {
    let mut comando = Command::new(executavel);
    if perfil.padrao {
        comando.env_remove("CLAUDE_CONFIG_DIR");
    } else {
        comando.env("CLAUDE_CONFIG_DIR", &perfil.pasta);
    }
    comando
}

fn cli(home: &Path, perfil: &Perfil) -> Result<Command, String> {
    let claude = localizar("claude", home).ok_or_else(|| "claude não instalado".to_string())?;
    Ok(comando_no_perfil(&claude, perfil))
}

fn rodar_cli(
    home: &Path,
    perfil: &Perfil,
    args: &[&str],
    pasta: Option<&Path>,
) -> Result<Vec<String>, String> {
    let mut comando = cli(home, perfil)?;
    comando.args(args);
    if let Some(pasta) = pasta {
        comando.current_dir(pasta);
    }
    let descricao = format!(
        "{} {}",
        Path::new(comando.get_program()).display(),
        args.join(" ")
    );
    rodar_comando(comando, descricao)
}

fn listar_marketplaces(home: &Path, perfil: &Perfil) -> Result<Vec<Value>, String> {
    let lista = cli(home, perfil)?
        .args(["plugin", "marketplace", "list", "--json"])
        .output()
        .map_err(|e| e.to_string())?;
    if !lista.status.success() {
        return Err(String::from_utf8_lossy(&lista.stderr).trim().to_string());
    }
    serde_json::from_slice(&lista.stdout).map_err(|e| format!("saída de marketplace list: {e}"))
}

fn nomes_marketplaces(itens: &[Value]) -> Vec<String> {
    itens
        .iter()
        .filter_map(|item| item.get("name").and_then(Value::as_str))
        .map(str::to_string)
        .collect()
}

pub fn garantir_marketplace(
    dotfiles: &Path,
    home: &Path,
    perfil: &Perfil,
) -> Result<Vec<String>, String> {
    let itens = listar_marketplaces(home, perfil)?;
    let registrado = itens.iter().any(|item| {
        item.get("name").and_then(Value::as_str) == Some(MARKETPLACE)
            && item.get("path").and_then(Value::as_str).map(Path::new) == Some(dotfiles)
    });
    if registrado {
        return Ok(vec![format!("ok      marketplace {MARKETPLACE}")]);
    }
    let dotfiles = dotfiles.to_string_lossy();
    rodar_cli(
        home,
        perfil,
        &["plugin", "marketplace", "add", &dotfiles],
        None,
    )
}

fn garantir_marketplace_externo(
    externo: &PackExterno,
    home: &Path,
    perfil: &Perfil,
) -> Result<Vec<String>, String> {
    let nome = &externo.marketplace.nome;
    let antes = nomes_marketplaces(&listar_marketplaces(home, perfil)?);
    if antes.contains(nome) {
        return Ok(vec![format!("ok      marketplace {nome}")]);
    }
    let log = rodar_cli(
        home,
        perfil,
        &["plugin", "marketplace", "add", &externo.marketplace.url],
        None,
    )?;
    let depois = nomes_marketplaces(&listar_marketplaces(home, perfil)?);
    if depois.contains(nome) {
        return Ok(log);
    }
    // O nome vem do marketplace.json do repositório, não do cadastro local.
    let novos: Vec<&String> = depois.iter().filter(|n| !antes.contains(n)).collect();
    Err(match novos.as_slice() {
        [declarado] => format!(
            "o repositório declara o marketplace {declarado:?}, não {nome:?}; \
             recadastre o pack externo usando {declarado:?}"
        ),
        _ => format!("marketplace {nome:?} não apareceu depois de adicionar o repositório"),
    })
}

pub fn ativar(
    dotfiles: &Path,
    raiz: &Path,
    home: &Path,
    perfil: &Perfil,
    pack: &str,
    projeto: &str,
) -> Result<Vec<String>, String> {
    let alvo = validar(dotfiles, &externos::caminho(home), raiz, pack, projeto)?;
    let mut log = match &alvo {
        Alvo::Interno(_) => garantir_marketplace(dotfiles, home, perfil)?,
        Alvo::Externo(e) => garantir_marketplace_externo(e, home, perfil)?,
    };
    let id = alvo.id_plugin();
    log.extend(rodar_cli(
        home,
        perfil,
        &["plugin", "install", &id, "--scope", "local"],
        Some(Path::new(projeto)),
    )?);
    log.extend(conferir_ativacao(Path::new(projeto), &id, true)?);
    // Proteção: a CLI pode responder sucesso sem registrar a instalação neste
    // perfil (ex.: projeto já ativo por outro perfil).
    let instalados = perfil.pasta.join("plugins/installed_plugins.json");
    if !tem_entrada_local(&instalados, &id, Path::new(projeto)) {
        log.push(format!(
            "o pack {id} não ficou instalado no perfil {}",
            perfil.nome
        ));
        return Err(log.join("\n"));
    }
    Ok(log)
}

/// O `installed_plugins.json` do perfil tem `id` no escopo local de `projeto`?
/// O caminho é comparado cru e canônico, porque a CLI grava o diretório real
/// e a interface manda o caminho como foi achado sob `~/dev`.
fn tem_entrada_local(instalados: &Path, id: &str, projeto: &Path) -> bool {
    let Some(valor) = fs::read_to_string(instalados)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
    else {
        return false;
    };
    let canonico = projeto.canonicalize().ok();
    let Some(entradas) = valor
        .get("plugins")
        .and_then(|p| p.get(id))
        .and_then(Value::as_array)
    else {
        return false;
    };
    entradas.iter().any(|entrada| {
        if entrada.get("scope").and_then(Value::as_str) != Some("local") {
            return false;
        }
        let Some(caminho) = entrada
            .get("projectPath")
            .and_then(Value::as_str)
            .map(Path::new)
        else {
            return false;
        };
        caminho == projeto
            || matches!(
                (caminho.canonicalize().ok(), &canonico),
                (Some(a), Some(b)) if &a == b
            )
    })
}

/// Algum perfil além de `atual` ainda tem `id` instalado em `projeto`?
fn usado_por_outro(perfis: &[Perfil], atual: &str, id: &str, projeto: &Path) -> bool {
    perfis
        .iter()
        .filter(|p| p.nome != atual)
        .any(|p| tem_entrada_local(&p.pasta.join("plugins/installed_plugins.json"), id, projeto))
}

/// Garante que o `.claude/settings.local.json` do próprio projeto ficou com
/// `enabledPlugins[id] == ativo` depois do comando da CLI.
///
/// Contorno de bug do Claude Code (2.1.314): no escopo local, um projeto cujo
/// caminho começa com o de outro (ex.: `app-web` e `app-web-runtime`) tem a
/// ativação gravada no arquivo do vizinho, e a CLI passa a responder "já
/// instalado". Aqui o arquivo do projeto é corrigido direto, preservando as
/// outras chaves.
fn conferir_ativacao(projeto: &Path, id: &str, ativo: bool) -> Result<Vec<String>, String> {
    let arquivo = projeto.join(".claude/settings.local.json");
    let mut settings: Value = match fs::read_to_string(&arquivo) {
        Ok(texto) => {
            serde_json::from_str(&texto).map_err(|e| format!("{}: {e}", arquivo.display()))?
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Value::Object(Default::default()),
        Err(e) => return Err(format!("{}: {e}", arquivo.display())),
    };
    if settings.pointer(&format!("/enabledPlugins/{id}")) == Some(&Value::Bool(ativo)) {
        return Ok(Vec::new());
    }
    // Desativar sem chave nenhuma já é o estado certo.
    if !ativo && settings.pointer(&format!("/enabledPlugins/{id}")).is_none() {
        return Ok(Vec::new());
    }
    let raiz = settings
        .as_object_mut()
        .ok_or_else(|| format!("{} não é um objeto JSON", arquivo.display()))?;
    let plugins = raiz
        .entry("enabledPlugins")
        .or_insert_with(|| Value::Object(Default::default()))
        .as_object_mut()
        .ok_or_else(|| format!("enabledPlugins inválido em {}", arquivo.display()))?;
    plugins.insert(id.to_string(), Value::Bool(ativo));
    fs::create_dir_all(projeto.join(".claude")).map_err(|e| e.to_string())?;
    let texto = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    fs::write(&arquivo, format!("{texto}\n")).map_err(|e| e.to_string())?;
    Ok(vec![format!(
        "contorno: a CLI não gravou {id}={ativo} em {}; gravado direto",
        arquivo.display()
    )])
}

pub fn desativar(
    dotfiles: &Path,
    raiz: &Path,
    home: &Path,
    perfil: &Perfil,
    pack: &str,
    projeto: &str,
) -> Result<Vec<String>, String> {
    let id = validar(dotfiles, &externos::caminho(home), raiz, pack, projeto)?.id_plugin();
    let mut log = rodar_cli(
        home,
        perfil,
        &["plugin", "uninstall", &id, "--scope", "local"],
        Some(Path::new(projeto)),
    )?;
    // O uninstall tira a chave do settings.local.json, que é do projeto e vale
    // para todos os perfis; se outro perfil ainda usa o pack, ela volta a true.
    let ainda_usado = usado_por_outro(&perfis::listar(home), &perfil.nome, &id, Path::new(projeto));
    log.extend(conferir_ativacao(Path::new(projeto), &id, ainda_usado)?);
    Ok(log)
}

/// Relê o catálogo do marketplace do pack. Roda uma vez antes de atualizar os
/// projetos: sem isso o `plugin update` compara com o catálogo antigo.
pub fn atualizar_marketplace(
    dotfiles: &Path,
    home: &Path,
    perfil: &Perfil,
    pack: &str,
) -> Result<Vec<String>, String> {
    let alvo = resolver_alvo(dotfiles, &externos::caminho(home), pack)?;
    let mut log = match &alvo {
        Alvo::Interno(_) => garantir_marketplace(dotfiles, home, perfil)?,
        Alvo::Externo(e) => garantir_marketplace_externo(e, home, perfil)?,
    };
    let nome = match &alvo {
        Alvo::Interno(_) => MARKETPLACE.to_string(),
        Alvo::Externo(e) => e.marketplace.nome.clone(),
    };
    log.extend(rodar_cli(
        home,
        perfil,
        &["plugin", "marketplace", "update", &nome],
        None,
    )?);
    Ok(log)
}

/// O install copia o plugin para o cache por versão; o update só traz a
/// cópia nova quando a `version` do plugin.json mudou. Sem `-y`: se um pack
/// externo passar a declarar um comando novo, a CLI recusa e o erro aparece
/// no log, em vez de aceitar o comando sem ninguém ver.
pub fn atualizar(
    dotfiles: &Path,
    raiz: &Path,
    home: &Path,
    perfil: &Perfil,
    pack: &str,
    projeto: &str,
) -> Result<Vec<String>, String> {
    let id = validar(dotfiles, &externos::caminho(home), raiz, pack, projeto)?.id_plugin();
    rodar_cli(
        home,
        perfil,
        &["plugin", "update", &id, "--scope", "local"],
        Some(Path::new(projeto)),
    )
}

pub fn instalar_requisito(
    dotfiles: &Path,
    home: &Path,
    pack: &str,
    id: &str,
) -> Result<Vec<String>, String> {
    // Requisitos são da máquina; o perfil só influi no `ativo_global`, que
    // aqui não importa.
    let packs = listar_packs(dotfiles, home, &perfis::resolver(home, "claude")?)?;
    let pack = packs
        .iter()
        .find(|p| p.nome == pack)
        .ok_or_else(|| format!("pack desconhecido: {pack}"))?;
    let requisito = pack
        .requisitos
        .iter()
        .find(|r| r.id == id)
        .ok_or_else(|| format!("requisito desconhecido: {id}"))?;
    // Mesma resolução da tela Máquina; aqui a ação é sempre a de instalar.
    let pendente = Requisito {
        instalado: false,
        ..requisito.clone()
    };
    let acao = crate::acoes::acoes_requisito(
        &pendente,
        &crate::acoes::Sistema {
            gerenciador: crate::acoes::gerenciador_da_maquina(home),
            pendentes: None,
        },
    )
    .into_iter()
    .next()
    .ok_or_else(|| requisito.ajuda.clone())?;
    Ok(crate::acoes::executar(home, &acao)?.log)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::externos::testes::exemplo;
    use crate::maquina::localizar_em;
    use std::env;

    fn pasta_temporaria(nome: &str) -> PathBuf {
        let pasta = env::temp_dir().join(format!("dotfiles-packs-{nome}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&pasta);
        fs::create_dir_all(&pasta).unwrap();
        pasta
    }

    fn escrever(caminho: &Path, texto: &str) {
        fs::create_dir_all(caminho.parent().unwrap()).unwrap();
        fs::write(caminho, texto).unwrap();
    }

    fn dotfiles_falso(nome: &str) -> PathBuf {
        let dotfiles = pasta_temporaria(nome);
        escrever(
            &dotfiles.join(".claude-plugin/marketplace.json"),
            r#"{"name":"dotfiles","plugins":[
                {"name":"gamedev","source":"./packs/gamedev","description":"Jogos"},
                {"name":"simples","source":"./packs/simples","description":"Sem requisitos"}
            ]}"#,
        );
        escrever(
            &dotfiles.join("packs/gamedev/requisitos.json"),
            r#"{"requisitos":[
                {"id":"existe","nome":"Existe","comando":"ferramenta-falsa","instalar":null,"ajuda":"a"},
                {"id":"falta","nome":"Falta","comando":"nao-existe-123","instalar":["x","y"],"ajuda":"b"}
            ]}"#,
        );
        fs::create_dir_all(dotfiles.join("packs/simples")).unwrap();
        dotfiles
    }

    #[test]
    fn lista_packs_e_marca_requisitos() {
        let dotfiles = dotfiles_falso("listar");
        let bin = pasta_temporaria("listar-bin");
        fs::write(bin.join("ferramenta-falsa"), "").unwrap();
        let pastas = vec![bin];

        let vazio = dotfiles.join("nao-existe");
        let packs =
            listar_packs_com(&dotfiles, &vazio, &vazio, |c| localizar_em(c, &pastas)).unwrap();
        assert_eq!(packs.len(), 2);
        assert_eq!(packs[0].nome, "gamedev");
        assert_eq!(packs[0].descricao, "Jogos");
        let estados: Vec<(&str, bool)> = packs[0]
            .requisitos
            .iter()
            .map(|r| (r.id.as_str(), r.instalado))
            .collect();
        assert_eq!(estados, vec![("existe", true), ("falta", false)]);
        assert_eq!(
            packs[0].requisitos[1].instalar,
            Some(vec!["x".to_string(), "y".to_string()])
        );
        assert_eq!(packs[1].nome, "simples");
        assert!(packs[1].requisitos.is_empty());
    }

    #[test]
    fn requisitos_antigos_e_novos() {
        let antigo: ArquivoRequisitos = serde_json::from_str(
            r#"{"requisitos":[{"id":"a","nome":"A","comando":"a","instalar":["x"],"ajuda":"h"}]}"#,
        )
        .unwrap();
        let r = &antigo.requisitos[0];
        assert_eq!(r.instalar, Some(vec!["x".to_string()]));
        assert_eq!((&r.atualizar, &r.pacotes), (&None, &None));

        let novo: ArquivoRequisitos = serde_json::from_str(
            r#"{"requisitos":[{"id":"b","nome":"B","comando":"b","instalar":null,
                "atualizar":["b","up"],"pacotes":{"pacman":"b-pkg","apt":"b-deb"},"ajuda":"h"}]}"#,
        )
        .unwrap();
        let r = &novo.requisitos[0];
        assert_eq!(r.atualizar, Some(vec!["b".to_string(), "up".to_string()]));
        assert_eq!(
            r.pacotes,
            Some(Pacotes {
                pacman: Some("b-pkg".into()),
                apt: Some("b-deb".into()),
                dnf: None,
            })
        );
    }

    #[test]
    fn mescla_internos_e_externos() {
        let dotfiles = dotfiles_falso("mesclar");
        let arquivo = dotfiles.join("externos.json");
        externos::adicionar(&arquivo, exemplo("work-x"), &[]).unwrap();
        let settings = dotfiles.join("settings.json");
        escrever(
            &settings,
            r#"{"enabledPlugins":{"handbook@empresa-exemplo":true,"gamedev@dotfiles":false}}"#,
        );

        let packs = listar_packs_com(&dotfiles, &arquivo, &settings, |_| None).unwrap();
        let resumo: Vec<(&str, &str, bool, bool)> = packs
            .iter()
            .map(|p| {
                (
                    p.nome.as_str(),
                    p.id_plugin.as_str(),
                    p.externo,
                    p.ativo_global,
                )
            })
            .collect();
        assert_eq!(
            resumo,
            vec![
                ("gamedev", "gamedev@dotfiles", false, false),
                ("simples", "simples@dotfiles", false, false),
                ("work-x", "handbook@empresa-exemplo", true, true),
            ]
        );
        assert_eq!(packs[0].marketplace_url, None);
        assert_eq!(
            packs[2].marketplace_url.as_deref(),
            Some("https://git.exemplo.com/time/handbook.git")
        );
        assert!(packs[2].requisitos.is_empty());
    }

    fn repo(caminho: &Path) {
        fs::create_dir_all(caminho.join(".git")).unwrap();
    }

    #[test]
    fn lista_projetos_da_arvore() {
        let raiz = pasta_temporaria("projetos");
        repo(&raiz.join("nivel1"));
        repo(&raiz.join("grupo/nivel2"));
        // Repositório dentro de repositório não aparece.
        repo(&raiz.join("nivel1/interno"));
        repo(&raiz.join("node_modules/pacote"));
        repo(&raiz.join(".oculta/repo"));
        // `.git` como arquivo (worktree) também conta.
        escrever(&raiz.join("grupo/worktree/.git"), "gitdir: x");
        escrever(
            &raiz.join("grupo/nivel2/.claude/settings.local.json"),
            r#"{"enabledPlugins":{"gamedev@dotfiles":true,"outro@dotfiles":false,"x@outromarket":true,"handbook@empresa-exemplo":true}}"#,
        );
        escrever(
            &raiz.join("nivel1/.claude/settings.local.json"),
            "{inválido",
        );

        let ids = HashMap::from([
            ("gamedev@dotfiles".to_string(), "gamedev".to_string()),
            ("outro@dotfiles".to_string(), "outro".to_string()),
            ("handbook@empresa-exemplo".to_string(), "work-x".to_string()),
        ]);
        let projetos = listar_projetos(&raiz, &ids, &Versoes::default());
        let nomes: Vec<&str> = projetos.iter().map(|p| p.nome.as_str()).collect();
        assert_eq!(nomes, vec!["grupo/nivel2", "grupo/worktree", "nivel1"]);
        assert_eq!(
            projetos[0].packs_ativos,
            vec!["gamedev".to_string(), "work-x".to_string()]
        );
        assert_eq!(projetos[0].caminho, raiz.join("grupo/nivel2"));
        assert!(projetos[2].packs_ativos.is_empty());
        assert!(projetos[0].defasados.is_empty());
        assert!(projetos[0].instalados.is_empty());
    }

    fn perfil(nome: &str, pasta: &Path, padrao: bool) -> Perfil {
        Perfil {
            nome: nome.to_string(),
            pasta: pasta.to_path_buf(),
            email: None,
            padrao,
            alias: None,
        }
    }

    fn instalados_json(entradas: &[(&str, &Path, &str)]) -> String {
        let mut plugins = serde_json::Map::new();
        for (id, projeto, versao) in entradas {
            plugins
                .entry(id.to_string())
                .or_insert_with(|| Value::Array(vec![]))
                .as_array_mut()
                .unwrap()
                .push(serde_json::json!({
                    "scope": "local",
                    "projectPath": projeto.to_string_lossy(),
                    "version": versao,
                }));
        }
        serde_json::json!({"version": 2, "plugins": plugins}).to_string()
    }

    #[test]
    fn ativo_no_projeto_sem_instalacao_no_perfil() {
        let dotfiles = dotfiles_falso("instalados");
        escrever(
            &dotfiles.join("packs/gamedev/.claude-plugin/plugin.json"),
            r#"{"name":"gamedev","version":"0.5.0"}"#,
        );
        let raiz = pasta_temporaria("instalados-raiz");
        let projeto = raiz.join("jogo");
        repo(&projeto);
        escrever(
            &projeto.join(".claude/settings.local.json"),
            r#"{"enabledPlugins":{"gamedev@dotfiles":true,"simples@dotfiles":true}}"#,
        );
        let ids = HashMap::from([
            ("gamedev@dotfiles".to_string(), "gamedev".to_string()),
            ("simples@dotfiles".to_string(), "simples".to_string()),
        ]);

        // Perfil "claude": gamedev antigo e simples. Perfil "claude-1": nada
        // neste projeto, gamedev em dia em outro.
        let do_claude = raiz.join("claude.json");
        escrever(
            &do_claude,
            &instalados_json(&[
                ("gamedev@dotfiles", &projeto, "0.1.0"),
                ("simples@dotfiles", &projeto, "1.0.0"),
            ]),
        );
        let do_claude_1 = raiz.join("claude-1.json");
        escrever(
            &do_claude_1,
            &instalados_json(&[("gamedev@dotfiles", Path::new("/dev/outro"), "0.5.0")]),
        );

        let no_claude = &listar_projetos(&raiz, &ids, &ler_versoes(&dotfiles, &do_claude))[0];
        assert_eq!(no_claude.packs_ativos, vec!["gamedev", "simples"]);
        assert_eq!(no_claude.instalados, vec!["gamedev", "simples"]);
        assert_eq!(no_claude.defasados.len(), 1);

        let no_claude_1 = &listar_projetos(&raiz, &ids, &ler_versoes(&dotfiles, &do_claude_1))[0];
        assert_eq!(no_claude_1.packs_ativos, vec!["gamedev", "simples"]);
        assert!(no_claude_1.instalados.is_empty());
        assert!(no_claude_1.defasados.is_empty());
    }

    #[test]
    fn defasado_so_num_perfil() {
        let dotfiles = dotfiles_falso("defasado-perfil");
        escrever(
            &dotfiles.join("packs/gamedev/.claude-plugin/plugin.json"),
            r#"{"name":"gamedev","version":"0.5.0"}"#,
        );
        let raiz = pasta_temporaria("defasado-perfil-raiz");
        let projeto = raiz.join("jogo");
        repo(&projeto);
        let ids = HashMap::from([("gamedev@dotfiles".to_string(), "gamedev".to_string())]);
        let antigo = raiz.join("claude.json");
        escrever(
            &antigo,
            &instalados_json(&[("gamedev@dotfiles", &projeto, "0.1.0")]),
        );
        let atual = raiz.join("claude-1.json");
        escrever(
            &atual,
            &instalados_json(&[("gamedev@dotfiles", &projeto, "0.5.0")]),
        );

        let com_antigo = &listar_projetos(&raiz, &ids, &ler_versoes(&dotfiles, &antigo))[0];
        assert_eq!(com_antigo.defasados.len(), 1);
        assert_eq!(com_antigo.instalados, vec!["gamedev"]);
        let com_atual = &listar_projetos(&raiz, &ids, &ler_versoes(&dotfiles, &atual))[0];
        assert!(com_atual.defasados.is_empty());
        assert_eq!(com_atual.instalados, vec!["gamedev"]);
    }

    #[test]
    fn cli_monta_o_ambiente_do_perfil() {
        let exe = Path::new("/usr/bin/claude");
        let envs = |c: &Command| -> Vec<(String, Option<String>)> {
            c.get_envs()
                .map(|(k, v)| {
                    (
                        k.to_string_lossy().into_owned(),
                        v.map(|v| v.to_string_lossy().into_owned()),
                    )
                })
                .collect()
        };

        let padrao = comando_no_perfil(exe, &perfil("claude", Path::new("/h/.claude"), true));
        assert_eq!(padrao.get_program(), exe.as_os_str());
        assert_eq!(envs(&padrao), vec![("CLAUDE_CONFIG_DIR".into(), None)]);

        let outro = comando_no_perfil(exe, &perfil("claude-1", Path::new("/h/.claude-1"), false));
        assert_eq!(
            envs(&outro),
            vec![("CLAUDE_CONFIG_DIR".into(), Some("/h/.claude-1".into()))]
        );
    }

    #[test]
    fn tem_entrada_local_confere_id_escopo_e_caminho() {
        let raiz = pasta_temporaria("entrada");
        let projeto = raiz.join("jogo");
        repo(&projeto);
        let atalho = raiz.join("atalho");
        std::os::unix::fs::symlink(&projeto, &atalho).unwrap();
        let instalados = raiz.join("installed_plugins.json");
        escrever(
            &instalados,
            &serde_json::json!({"version": 2, "plugins": {
                "gamedev@dotfiles": [
                    {"scope": "user", "projectPath": null, "version": "1"},
                    {"scope": "local", "projectPath": projeto, "version": "1"}
                ],
                "simples@dotfiles": [
                    {"scope": "project", "projectPath": projeto, "version": "1"}
                ]
            }})
            .to_string(),
        );

        assert!(tem_entrada_local(&instalados, "gamedev@dotfiles", &projeto));
        // Barra final e symlink casam pela forma canônica.
        assert!(tem_entrada_local(
            &instalados,
            "gamedev@dotfiles",
            &raiz.join("jogo/")
        ));
        assert!(tem_entrada_local(&instalados, "gamedev@dotfiles", &atalho));
        // Escopo que não é local, outro projeto, outro id, arquivo ausente.
        assert!(!tem_entrada_local(
            &instalados,
            "simples@dotfiles",
            &projeto
        ));
        assert!(!tem_entrada_local(&instalados, "gamedev@dotfiles", &raiz));
        assert!(!tem_entrada_local(&instalados, "outro@dotfiles", &projeto));
        assert!(!tem_entrada_local(
            &raiz.join("nao-existe.json"),
            "gamedev@dotfiles",
            &projeto
        ));
    }

    #[test]
    fn desativar_preserva_projeto_se_outro_perfil_usa() {
        let raiz = pasta_temporaria("outro-perfil");
        let projeto = raiz.join("dev/jogo");
        repo(&projeto);
        let atalho = raiz.join("atalho");
        std::os::unix::fs::symlink(&projeto, &atalho).unwrap();
        let id = "gamedev@dotfiles";
        let claude = perfil("claude", &raiz.join(".claude"), true);
        let claude_1 = perfil("claude-1", &raiz.join(".claude-1"), false);
        let claude_3 = perfil("claude-3", &raiz.join(".claude-3"), false);
        // O perfil "claude" gravou o caminho pelo symlink.
        for p in [&claude, &claude_1] {
            let caminho = if p.padrao { &atalho } else { &projeto };
            escrever(
                &p.pasta.join("plugins/installed_plugins.json"),
                &instalados_json(&[(id, caminho, "1")]),
            );
        }
        let perfis = vec![claude, claude_1, claude_3];

        // Outro perfil ainda usa: o uninstall tirou a chave e ela volta a true.
        assert!(usado_por_outro(&perfis, "claude-1", id, &projeto));
        conferir_ativacao(&projeto, id, true).unwrap();
        let settings: Value = serde_json::from_str(
            &fs::read_to_string(projeto.join(".claude/settings.local.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(settings["enabledPlugins"][id], true);

        // O perfil atual é ignorado mesmo tendo a entrada.
        let so_claude_1 = vec![perfis[1].clone(), perfis[2].clone()];
        assert!(!usado_por_outro(&so_claude_1, "claude-1", id, &projeto));
        // Último perfil a usar o pack: os outros não têm a entrada.
        assert!(!usado_por_outro(&perfis[1..], "claude-1", id, &projeto));
        // Entrada de outro projeto não conta.
        assert!(!usado_por_outro(&perfis, "claude-3", id, &raiz.join("dev")));
    }

    #[test]
    fn detecta_pack_defasado_no_escopo_local() {
        let dotfiles = dotfiles_falso("defasado");
        escrever(
            &dotfiles.join("packs/gamedev/.claude-plugin/plugin.json"),
            r#"{"name":"gamedev","version":"0.5.0"}"#,
        );
        let instalados = dotfiles.join("installed_plugins.json");
        escrever(
            &instalados,
            r#"{"version":2,"plugins":{"gamedev@dotfiles":[
                {"scope":"user","projectPath":null,"version":"0.1.0"},
                {"scope":"local","projectPath":"/dev/velho","version":"0.1.0"},
                {"scope":"local","projectPath":"/dev/novo","version":"0.5.0"}
            ]}}"#,
        );
        let versoes = ler_versoes(&dotfiles, &instalados);
        let ids = HashMap::from([("gamedev@dotfiles".to_string(), "gamedev".to_string())]);

        assert_eq!(
            defasados(Path::new("/dev/velho"), &ids, &versoes),
            vec![PackDefasado {
                pack: "gamedev".to_string(),
                instalada: "0.1.0".to_string(),
                atual: "0.5.0".to_string(),
            }]
        );
        assert!(defasados(Path::new("/dev/novo"), &ids, &versoes).is_empty());
        // Projeto sem instalação local, ou pack sem manifesto, não é defasado.
        assert!(defasados(Path::new("/dev/outro"), &ids, &versoes).is_empty());
        // Sem o arquivo de instalados nenhum projeto aparece defasado.
        let sem_arquivo = ler_versoes(&dotfiles, &dotfiles.join("nao-existe.json"));
        assert!(defasados(Path::new("/dev/velho"), &ids, &sem_arquivo).is_empty());
    }

    #[test]
    fn validar_rejeita_entradas_invalidas() {
        let dotfiles = dotfiles_falso("validar");
        let base = pasta_temporaria("validar-raiz");
        let raiz = base.join("dev");
        repo(&raiz.join("projeto"));
        repo(&base.join("fora"));
        fs::create_dir_all(raiz.join("sem-git")).unwrap();
        let projeto = raiz.join("projeto");
        let p = |c: &Path| c.to_string_lossy().into_owned();
        let arquivo = base.join("externos.json");
        externos::adicionar(&arquivo, exemplo("work-x"), &[]).unwrap();
        let validar =
            |pack: &str, projeto: &str| validar(&dotfiles, &arquivo, &raiz, pack, projeto);

        assert!(matches!(
            validar("gamedev", &p(&projeto)),
            Ok(Alvo::Interno(_))
        ));
        match validar("work-x", &p(&projeto)) {
            Ok(alvo @ Alvo::Externo(_)) => assert_eq!(alvo.id_plugin(), "handbook@empresa-exemplo"),
            _ => panic!("work-x deveria ser externo"),
        }
        let erro = validar("desconhecido", &p(&projeto)).unwrap_err();
        assert!(erro.contains("pack desconhecido"), "{erro}");
        let erro = validar("gamedev", &p(&base.join("fora"))).unwrap_err();
        assert!(erro.contains("fora de"), "{erro}");
        let erro = validar("gamedev", &p(&raiz.join("../fora"))).unwrap_err();
        assert!(erro.contains("fora de"), "{erro}");
        let erro = validar("gamedev", &p(&raiz.join("sem-git"))).unwrap_err();
        assert!(erro.contains("não é repositório"), "{erro}");
        assert!(validar("gamedev", &p(&raiz)).is_err());
    }

    #[test]
    fn sem_cores_remove_sequencias_do_terminal() {
        assert_eq!(
            sem_cores("\u{1b}[0;32m[INFO]\u{1b}[0m Installing rtk..."),
            "[INFO] Installing rtk..."
        );
        assert_eq!(sem_cores("texto comum [1/2]"), "texto comum [1/2]");
    }

    #[test]
    fn conferir_ativacao_corrige_o_arquivo_do_proprio_projeto() {
        let projeto = pasta_temporaria("conferir");
        let arquivo = projeto.join(".claude/settings.local.json");
        let ler =
            || -> Value { serde_json::from_str(&fs::read_to_string(&arquivo).unwrap()).unwrap() };

        // Arquivo ausente (o caso do bug): cria com a ativação.
        let log = conferir_ativacao(&projeto, "handbook@empresa-exemplo", true).unwrap();
        assert_eq!(log.len(), 1, "{log:?}");
        assert_eq!(ler()["enabledPlugins"]["handbook@empresa-exemplo"], true);

        // Já certo: não grava nem registra contorno.
        assert!(
            conferir_ativacao(&projeto, "handbook@empresa-exemplo", true)
                .unwrap()
                .is_empty()
        );

        // Outras chaves e plugins ficam intactos.
        fs::write(
            &arquivo,
            r#"{"permissions":{"allow":["x"]},"enabledPlugins":{"outro@m":true}}"#,
        )
        .unwrap();
        conferir_ativacao(&projeto, "handbook@empresa-exemplo", true).unwrap();
        let s = ler();
        assert_eq!(s["permissions"]["allow"][0], "x");
        assert_eq!(s["enabledPlugins"]["outro@m"], true);
        assert_eq!(s["enabledPlugins"]["handbook@empresa-exemplo"], true);

        // Desativar: true vira false; sem a chave, nada a fazer.
        conferir_ativacao(&projeto, "handbook@empresa-exemplo", false).unwrap();
        assert_eq!(ler()["enabledPlugins"]["handbook@empresa-exemplo"], false);
        assert!(conferir_ativacao(&projeto, "nunca@m", false)
            .unwrap()
            .is_empty());
    }

    /// Diagnóstico manual, só leitura: `cargo test -- --ignored --nocapture`.
    /// O perfil vem de `DOTFILES_PERFIL` (padrão `claude`).
    #[test]
    #[ignore]
    fn imprime_packs_e_projetos_reais() {
        let home = PathBuf::from(env::var_os("HOME").unwrap());
        let nome = env::var("DOTFILES_PERFIL").unwrap_or_else(|_| "claude".to_string());
        let perfil = perfis::resolver(&home, &nome).unwrap();
        println!("perfil {} em {}", perfil.nome, perfil.pasta.display());
        let packs = listar_packs(&home.join("dotfiles"), &home, &perfil).unwrap();
        let ids = mapa_ids(&packs);
        for p in packs {
            println!(
                "pack {} — {} [externo={} id_plugin={} ativo_global={}]",
                p.nome, p.descricao, p.externo, p.id_plugin, p.ativo_global
            );
            for r in p.requisitos {
                println!(
                    "  {} {} ({})",
                    if r.instalado { "✓" } else { "✗" },
                    r.nome,
                    r.comando
                );
            }
        }
        let versoes = ler_versoes(
            &home.join("dotfiles"),
            &perfil.pasta.join("plugins/installed_plugins.json"),
        );
        for p in listar_projetos(&home.join("dev"), &ids, &versoes) {
            println!(
                "{:<40} ativos={:?} instalados={:?} {:?}",
                p.nome, p.packs_ativos, p.instalados, p.defasados
            );
        }
    }
}
