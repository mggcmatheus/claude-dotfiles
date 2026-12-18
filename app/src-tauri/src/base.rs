//! Base da configuração: links de ~/.claude para o repositório e mescla do
//! settings.json. Porta para Rust o que o install.sh faz (sem os instaladores).

use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::os::unix::fs::{symlink, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::maquina::localizar;

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum EstadoLink {
    Ok,
    Falta,
    /// Symlink apontando para outro lugar (ver `Link::aponta_para`).
    Outro,
    /// Arquivo ou pasta comum no destino.
    Arquivo,
}

#[derive(Debug, Serialize)]
pub struct Link {
    pub origem: PathBuf,
    pub destino: PathBuf,
    pub estado: EstadoLink,
    /// Preenchido só quando o estado é `outro`.
    pub aponta_para: Option<PathBuf>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Diferenca {
    pub caminho: String,
    pub repositorio: Option<Value>,
    pub maquina: Option<Value>,
    /// A mescla vai apagar esta chave do perfil (está em settings-remover.json).
    pub remover: bool,
}

pub fn claude_dir(home: &Path) -> PathBuf {
    match std::env::var_os("CLAUDE_CONFIG_DIR") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => home.join(".claude"),
    }
}

/// Pares (origem, destino) na mesma ordem do install.sh.
fn pares(dotfiles: &Path, claude_dir: &Path) -> Vec<(PathBuf, PathBuf)> {
    let src = dotfiles.join("claude");
    let mut pares: Vec<(PathBuf, PathBuf)> =
        ["CLAUDE.md", "RTK.md", "rules", "agents", "output-styles"]
            .iter()
            .map(|nome| (src.join(nome), claude_dir.join(nome)))
            .collect();

    // Skill por skill: ~/.claude/skills também guarda as sincronizadas da
    // conta (skills/synced), que não podem ser substituídas.
    let mut skills: Vec<PathBuf> = fs::read_dir(src.join("skills"))
        .map(|entradas| {
            entradas
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.is_dir())
                .collect()
        })
        .unwrap_or_default();
    skills.sort();
    for skill in skills {
        if let Some(nome) = skill.file_name() {
            let destino = claude_dir.join("skills").join(nome);
            pares.push((skill, destino));
        }
    }
    pares
}

fn estado(origem: &Path, destino: &Path) -> (EstadoLink, Option<PathBuf>) {
    match fs::read_link(destino) {
        Ok(alvo) if alvo == origem => (EstadoLink::Ok, None),
        Ok(alvo) => (EstadoLink::Outro, Some(alvo)),
        Err(_) if destino.exists() => (EstadoLink::Arquivo, None),
        Err(_) => (EstadoLink::Falta, None),
    }
}

pub fn estado_links(dotfiles: &Path, claude_dir: &Path) -> Vec<Link> {
    pares(dotfiles, claude_dir)
        .into_iter()
        .map(|(origem, destino)| {
            let (estado, aponta_para) = estado(&origem, &destino);
            Link {
                origem,
                destino,
                estado,
                aponta_para,
            }
        })
        .collect()
}

fn ler_json(caminho: &Path) -> Result<Option<Value>, String> {
    match fs::read_to_string(caminho) {
        Ok(texto) => serde_json::from_str(&texto)
            .map(Some)
            .map_err(|e| format!("{}: {e}", caminho.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", caminho.display())),
    }
}

fn achatar(valor: &Value, prefixo: &str, folhas: &mut BTreeMap<String, Value>) {
    match valor {
        // Objeto vazio aninhado vira folha para não sumir do diff.
        Value::Object(mapa) if !mapa.is_empty() => {
            for (chave, filho) in mapa {
                let caminho = if prefixo.is_empty() {
                    chave.clone()
                } else {
                    format!("{prefixo}.{chave}")
                };
                achatar(filho, &caminho, folhas);
            }
        }
        _ if prefixo.is_empty() => {}
        _ => {
            folhas.insert(prefixo.to_string(), valor.clone());
        }
    }
}

fn obter<'a>(valor: &'a Value, caminho: &str) -> Option<&'a Value> {
    caminho
        .split('.')
        .try_fold(valor, |atual, chave| atual.as_object()?.get(chave))
}

/// Lista de caminhos a apagar do perfil (array de strings com "." entre os
/// níveis, ex.: "env.FOO"). A mescla só soma chaves; sem esta lista, o que
/// saiu do repositório ficaria no perfil para sempre. Uma chave com "." no
/// próprio nome não pode ser listada. Arquivo ausente é lista vazia.
fn ler_remocoes(caminho: &Path) -> Result<Vec<String>, String> {
    let Some(lista) = ler_json(caminho)? else {
        return Ok(Vec::new());
    };
    serde_json::from_value(lista).map_err(|e| format!("{}: {e}", caminho.display()))
}

/// O que o perfil deve receber: a base (`claude/settings.json`) com a
/// sobreposição do perfil por cima, e as remoções das duas listas
/// (`claude/settings-remover.json` e a do perfil). Existe porque as contas
/// diferem: a de trabalho bloqueia artefatos e as pessoais não.
struct Configuracao {
    settings: Value,
    remocoes: Vec<String>,
}

/// `perfil` é o nome já validado por `perfis::resolver` (`claude` ou
/// `claude-<sufixo>`), então não escapa de `claude/perfis/`.
fn configuracao(dotfiles: &Path, perfil: &str) -> Result<Configuracao, String> {
    let raiz = dotfiles.join("claude");
    let do_perfil = raiz.join("perfis").join(perfil);
    let caminho_base = raiz.join("settings.json");
    let base =
        ler_json(&caminho_base)?.ok_or_else(|| format!("{} não existe", caminho_base.display()))?;
    let settings = match ler_json(&do_perfil.join("settings.json"))? {
        Some(sobreposicao) => mesclar(&base, &sobreposicao),
        None => base,
    };
    let mut remocoes = ler_remocoes(&raiz.join("settings-remover.json"))?;
    remocoes.extend(ler_remocoes(&do_perfil.join("settings-remover.json"))?);
    // Chave nas settings e na lista é contradição: a mescla a poria e tiraria.
    if let Some(c) = remocoes.iter().find(|c| obter(&settings, c).is_some()) {
        return Err(format!(
            "{c} está nas settings do perfil {perfil} e na lista de remoção"
        ));
    }
    Ok(Configuracao { settings, remocoes })
}

/// Apaga o caminho, se existir. Não remove o objeto pai que ficar vazio.
fn remover(valor: &mut Value, caminho: &str) -> bool {
    let mut partes: Vec<&str> = caminho.split('.').collect();
    let Some(ultima) = partes.pop() else {
        return false;
    };
    let mut atual = valor;
    for chave in partes {
        match atual.get_mut(chave) {
            Some(filho) => atual = filho,
            None => return false,
        }
    }
    // shift_remove mantém a ordem das chaves (swap_remove, o padrão de
    // Map::remove com preserve_order, reordenaria o arquivo).
    atual
        .as_object_mut()
        .is_some_and(|mapa| mapa.shift_remove(ultima).is_some())
}

pub fn diff_settings(
    dotfiles: &Path,
    claude_dir: &Path,
    perfil: &str,
) -> Result<Vec<Diferenca>, String> {
    let Configuracao {
        settings: repo,
        remocoes,
    } = configuracao(dotfiles, perfil)?;
    let mut maquina = ler_json(&claude_dir.join("settings.json"))?.unwrap_or(Value::Null);
    // O caminho do node na statusLine muda por máquina.
    if let Value::Object(mapa) = &mut maquina {
        mapa.remove("statusLine");
    }

    let mut folhas_repo = BTreeMap::new();
    let mut folhas_maquina = BTreeMap::new();
    achatar(&repo, "", &mut folhas_repo);
    achatar(&maquina, "", &mut folhas_maquina);

    let mut caminhos: Vec<&String> = folhas_repo.keys().chain(folhas_maquina.keys()).collect();
    caminhos.sort();
    caminhos.dedup();
    Ok(caminhos
        .into_iter()
        .filter_map(|caminho| {
            let r = folhas_repo.get(caminho);
            let m = folhas_maquina.get(caminho);
            (r != m).then(|| Diferenca {
                caminho: caminho.clone(),
                repositorio: r.cloned(),
                maquina: m.cloned(),
                // A folha pode estar dentro de um caminho removido ("env.FOO.x").
                remover: m.is_some()
                    && remocoes.iter().any(|c| {
                        caminho == c
                            || caminho
                                .strip_prefix(c.as_str())
                                .is_some_and(|resto| resto.starts_with('.'))
                    }),
            })
        })
        .collect())
}

/// Equivalente a `jq -s '.[0] * .[1]'` com .[0] = máquina e .[1] = repositório.
pub fn mesclar(maquina: &Value, repo: &Value) -> Value {
    match (maquina, repo) {
        (Value::Object(m), Value::Object(r)) => {
            let mut resultado: Map<String, Value> = m.clone();
            for (chave, valor_repo) in r {
                let novo = match m.get(chave) {
                    Some(valor_maquina) => mesclar(valor_maquina, valor_repo),
                    None => valor_repo.clone(),
                };
                resultado.insert(chave.clone(), novo);
            }
            Value::Object(resultado)
        }
        _ => repo.clone(),
    }
}

fn mover_para_backup(destino: &Path, backup_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(backup_dir).map_err(|e| e.to_string())?;
    let nome = destino
        .file_name()
        .ok_or_else(|| format!("destino sem nome: {}", destino.display()))?;
    fs::rename(destino, backup_dir.join(nome))
        .map_err(|e| format!("backup de {}: {e}", destino.display()))
}

fn gravar_settings(destino: &Path, valor: &Value) -> Result<(), String> {
    let texto = serde_json::to_string_pretty(valor).map_err(|e| e.to_string())?;
    fs::write(destino, format!("{texto}\n")).map_err(|e| e.to_string())
}

fn mesclar_settings(
    config: &Configuracao,
    destino: &Path,
    backup_dir: &Path,
    log: &mut Vec<String>,
) -> Result<(), String> {
    let Some(atual) = ler_json(destino)? else {
        gravar_settings(destino, &config.settings)?;
        log.push(format!("copiado {}", destino.display()));
        return Ok(());
    };

    let mut mesclado = mesclar(&atual, &config.settings);
    for caminho in &config.remocoes {
        if remover(&mut mesclado, caminho) {
            log.push(format!("remove  {caminho}"));
        }
    }
    if mesclado == atual {
        log.push(format!("ok      {}", destino.display()));
        return Ok(());
    }
    fs::create_dir_all(backup_dir).map_err(|e| e.to_string())?;
    fs::copy(destino, backup_dir.join("settings.json")).map_err(|e| e.to_string())?;
    gravar_settings(destino, &mesclado)?;
    log.push(format!("mesclado {}", destino.display()));
    Ok(())
}

/// Copia `claude/claude-hud.json` para o config do plugin do perfil. É cópia e
/// não link porque o claude-hud ignora um `config.json` que seja symlink. Se o
/// perfil já tem outro conteúdo (ex.: um `/claude-hud:configure` local), o
/// original vai para o backup, como acontece com os links.
fn copiar_config_hud(
    dotfiles: &Path,
    claude_dir: &Path,
    backup_dir: &Path,
    log: &mut Vec<String>,
) -> Result<(), String> {
    let origem = dotfiles.join("claude/claude-hud.json");
    if !origem.is_file() {
        return Ok(());
    }
    let conteudo = fs::read(&origem).map_err(|e| format!("{}: {e}", origem.display()))?;
    let destino = claude_dir.join("plugins/claude-hud/config.json");
    let mostrar = destino.display();

    if let Ok(meta) = fs::symlink_metadata(&destino) {
        let igual = meta.is_file() && fs::read(&destino).is_ok_and(|atual| atual == conteudo);
        if igual {
            log.push(format!("ok      {mostrar}"));
            return Ok(());
        }
        fs::create_dir_all(backup_dir).map_err(|e| e.to_string())?;
        fs::rename(&destino, backup_dir.join("claude-hud.json"))
            .map_err(|e| format!("backup de {mostrar}: {e}"))?;
        log.push(format!("backup  {mostrar}"));
    }

    fs::create_dir_all(destino.parent().ok_or("destino sem pasta")?).map_err(|e| e.to_string())?;
    let mut arquivo = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&destino)
        .map_err(|e| format!("{mostrar}: {e}"))?;
    arquivo
        .write_all(&conteudo)
        .map_err(|e| format!("{mostrar}: {e}"))?;
    log.push(format!("copiado {mostrar}"));
    Ok(())
}

pub fn aplicar_base(
    dotfiles: &Path,
    claude_dir: &Path,
    perfil: &str,
    agora: &str,
) -> Result<Vec<String>, String> {
    // Lido antes dos links: settings inválido ou em conflito não deixa a base
    // pela metade.
    let config = configuracao(dotfiles, perfil)?;
    let backup_dir = claude_dir.join("backups").join(format!("dotfiles-{agora}"));
    fs::create_dir_all(claude_dir.join("skills")).map_err(|e| e.to_string())?;

    let mut log = Vec::new();
    for link in estado_links(dotfiles, claude_dir) {
        let destino = link.destino.display();
        if link.estado == EstadoLink::Ok {
            log.push(format!("ok      {destino}"));
            continue;
        }
        if link.estado != EstadoLink::Falta {
            mover_para_backup(&link.destino, &backup_dir)?;
            log.push(format!("backup  {destino}"));
        }
        symlink(&link.origem, &link.destino).map_err(|e| format!("link {destino}: {e}"))?;
        log.push(format!("link    {destino} -> {}", link.origem.display()));
    }

    mesclar_settings(
        &config,
        &claude_dir.join("settings.json"),
        &backup_dir,
        &mut log,
    )?;
    copiar_config_hud(dotfiles, claude_dir, &backup_dir, &mut log)?;
    Ok(log)
}

/// Data/hora local no formato do install.sh, via `date` para não depender de
/// crate de data.
pub fn agora() -> Result<String, String> {
    let saida = Command::new("date")
        .arg("+%Y%m%dT%H%M%S")
        .output()
        .map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&saida.stdout).trim().to_string())
}

pub fn clonar(home: &Path) -> Result<String, String> {
    let destino = home.join("dotfiles");
    if destino.exists() {
        return Err(format!("{} já existe", destino.display()));
    }
    let gh = localizar("gh", home).ok_or("gh não instalado")?;
    let saida = Command::new(gh)
        .args(["repo", "clone", "mggcmatheus/claude-dotfiles"])
        .arg(&destino)
        .output()
        .map_err(|e| e.to_string())?;
    if saida.status.success() {
        Ok(format!("clonado em {}", destino.display()))
    } else {
        Err(String::from_utf8_lossy(&saida.stderr).trim().to_string())
    }
}

pub fn abrir_login_github(home: &Path) -> Result<(), String> {
    abrir_terminal(home, "gh auth login")
}

/// Abre um terminal rodando `script` em `sh -c`.
pub fn abrir_terminal(home: &Path, script: &str) -> Result<(), String> {
    // O `read` segura o terminal aberto para o usuário ver o resultado.
    let completo = format!("{script}; echo; echo 'Pode fechar esta janela.'; read -r _");
    // Aberto pelo menu, o app não tem as pastas de usuário no PATH; o script
    // precisa delas para achar claude, gh etc.
    let mut pastas: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|path| std::env::split_paths(&path).collect())
        .unwrap_or_default();
    pastas.extend(crate::maquina::pastas_extras(home));
    let path = std::env::join_paths(pastas).map_err(|e| e.to_string())?;
    let mut candidatos: Vec<(String, Vec<&str>)> = Vec::new();
    if let Some(t) = std::env::var_os("TERMINAL").filter(|t| !t.is_empty()) {
        candidatos.push((t.to_string_lossy().into_owned(), vec!["-e"]));
    }
    candidatos.push(("konsole".into(), vec!["-e"]));
    candidatos.push(("gnome-terminal".into(), vec!["--"]));
    candidatos.push(("kitty".into(), vec![]));
    candidatos.push(("alacritty".into(), vec!["-e"]));
    candidatos.push(("xterm".into(), vec!["-e"]));

    for (nome, prefixo) in candidatos {
        let executavel = if nome.contains('/') {
            Some(PathBuf::from(&nome)).filter(|p| p.is_file())
        } else {
            localizar(&nome, home)
        };
        if let Some(executavel) = executavel {
            Command::new(executavel)
                .args(prefixo)
                .args(["sh", "-c", &completo])
                .env("PATH", &path)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
    }
    Err(format!(
        "nenhum terminal encontrado; rode `{script}` num terminal"
    ))
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;
    use std::env;

    fn pasta_temporaria(nome: &str) -> PathBuf {
        let pasta = env::temp_dir().join(format!("dotfiles-base-{nome}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&pasta);
        fs::create_dir_all(&pasta).unwrap();
        pasta
    }

    /// Monta um repositório falso e um claude_dir com settings próprio.
    fn cenario(nome: &str) -> (PathBuf, PathBuf) {
        let raiz = pasta_temporaria(nome);
        let dotfiles = raiz.join("dotfiles");
        let src = dotfiles.join("claude");
        for pasta in ["rules", "agents", "output-styles", "skills/exemplo"] {
            fs::create_dir_all(src.join(pasta)).unwrap();
        }
        fs::write(src.join("CLAUDE.md"), "x").unwrap();
        fs::write(src.join("RTK.md"), "x").unwrap();
        fs::write(
            src.join("settings.json"),
            r#"{"model":"opus","hooks":{"A":1}}"#,
        )
        .unwrap();

        let claude_dir = raiz.join("claude");
        fs::create_dir_all(&claude_dir).unwrap();
        fs::write(
            claude_dir.join("settings.json"),
            r#"{"statusLine":{"command":"x"},"model":"local","hooks":{"B":2}}"#,
        )
        .unwrap();
        (dotfiles, claude_dir)
    }

    fn settings(claude_dir: &Path) -> Value {
        serde_json::from_str(&fs::read_to_string(claude_dir.join("settings.json")).unwrap())
            .unwrap()
    }

    #[test]
    fn antes_de_aplicar_links_faltam_e_diff_aparece() {
        let (dotfiles, claude_dir) = cenario("antes");
        let links = estado_links(&dotfiles, &claude_dir);
        assert_eq!(links.len(), 6);
        assert!(links.iter().all(|l| l.estado == EstadoLink::Falta));

        let diff = diff_settings(&dotfiles, &claude_dir, "claude").unwrap();
        assert_eq!(
            diff,
            vec![
                Diferenca {
                    caminho: "hooks.A".into(),
                    repositorio: Some(json!(1)),
                    maquina: None,
                    remover: false
                },
                Diferenca {
                    caminho: "hooks.B".into(),
                    repositorio: None,
                    maquina: Some(json!(2)),
                    remover: false
                },
                Diferenca {
                    caminho: "model".into(),
                    repositorio: Some(json!("opus")),
                    maquina: Some(json!("local")),
                    remover: false
                },
            ]
        );
    }

    fn escrever_remocoes(dotfiles: &Path, texto: &str) {
        fs::write(dotfiles.join("claude/settings-remover.json"), texto).unwrap();
    }

    #[test]
    fn aplicar_remove_so_o_que_esta_na_lista() {
        let (dotfiles, claude_dir) = cenario("remove");
        escrever_remocoes(&dotfiles, r#"["hooks.B","nao.existe"]"#);

        let diff = diff_settings(&dotfiles, &claude_dir, "claude").unwrap();
        let marcadas: Vec<&str> = diff
            .iter()
            .filter(|d| d.remover)
            .map(|d| d.caminho.as_str())
            .collect();
        assert_eq!(marcadas, vec!["hooks.B"]);

        let log = aplicar_base(&dotfiles, &claude_dir, "claude", "T1").unwrap();
        assert!(log.iter().any(|l| l == "remove  hooks.B"), "{log:?}");
        // statusLine fica: só some o que a lista nomeia.
        assert_eq!(
            settings(&claude_dir),
            json!({"statusLine":{"command":"x"},"model":"opus","hooks":{"A":1}})
        );
        assert!(claude_dir
            .join("backups/dotfiles-T1/settings.json")
            .is_file());

        let log = aplicar_base(&dotfiles, &claude_dir, "claude", "T2").unwrap();
        assert!(log.iter().all(|l| l.starts_with("ok ")), "{log:?}");
    }

    #[test]
    fn remocao_de_objeto_leva_as_chaves_de_dentro() {
        let (dotfiles, claude_dir) = cenario("remove-objeto");
        escrever_remocoes(&dotfiles, r#"["statusLine"]"#);
        fs::write(
            claude_dir.join("settings.json"),
            r#"{"statusLine":{"command":"x","padding":0},"model":"opus","hooks":{"A":1}}"#,
        )
        .unwrap();

        let diff = diff_settings(&dotfiles, &claude_dir, "claude").unwrap();
        // O diff ignora statusLine por caminho de máquina; nada a marcar.
        assert!(diff.iter().all(|d| !d.remover));

        aplicar_base(&dotfiles, &claude_dir, "claude", "T1").unwrap();
        assert_eq!(
            settings(&claude_dir),
            json!({"model":"opus","hooks":{"A":1}})
        );
    }

    #[test]
    fn chave_no_repo_e_na_lista_de_remocao_e_erro() {
        let (dotfiles, claude_dir) = cenario("conflito");
        escrever_remocoes(&dotfiles, r#"["hooks.A"]"#);
        let erro = aplicar_base(&dotfiles, &claude_dir, "claude", "T1").unwrap_err();
        assert!(erro.contains("hooks.A"), "{erro}");
        assert!(diff_settings(&dotfiles, &claude_dir, "claude").is_err());
        // Falha antes de criar links e de tocar no settings do perfil.
        assert!(estado_links(&dotfiles, &claude_dir)
            .iter()
            .all(|l| l.estado == EstadoLink::Falta));
        assert_eq!(settings(&claude_dir)["hooks"], json!({"B":2}));
    }

    fn escrever_do_perfil(dotfiles: &Path, perfil: &str, arquivo: &str, texto: &str) {
        let pasta = dotfiles.join("claude/perfis").join(perfil);
        fs::create_dir_all(&pasta).unwrap();
        fs::write(pasta.join(arquivo), texto).unwrap();
    }

    #[test]
    fn sobreposicao_vale_so_para_o_perfil_dela() {
        let (dotfiles, claude_dir) = cenario("sobreposicao");
        escrever_do_perfil(
            &dotfiles,
            "claude",
            "settings.json",
            r#"{"enableArtifact":false,"hooks":{"A":9}}"#,
        );
        // O repo vence o perfil nas chaves em comum e a sobreposição vence o repo.
        aplicar_base(&dotfiles, &claude_dir, "claude", "T1").unwrap();
        assert_eq!(
            settings(&claude_dir),
            json!({"statusLine":{"command":"x"},"model":"opus","hooks":{"A":9,"B":2},"enableArtifact":false})
        );

        // Outro perfil não recebe a sobreposição do primeiro.
        let (dotfiles, outro) = cenario("sobreposicao-outro");
        escrever_do_perfil(
            &dotfiles,
            "claude",
            "settings.json",
            r#"{"enableArtifact":false}"#,
        );
        aplicar_base(&dotfiles, &outro, "claude-1", "T1").unwrap();
        assert!(settings(&outro).get("enableArtifact").is_none());
    }

    #[test]
    fn remocao_do_perfil_soma_com_a_global() {
        let (dotfiles, claude_dir) = cenario("remocao-perfil");
        escrever_remocoes(&dotfiles, r#"["hooks.B"]"#);
        escrever_do_perfil(&dotfiles, "claude", "settings-remover.json", r#"["model"]"#);
        // "model" está na base: remover um caminho que as settings do perfil
        // trazem é contradição.
        assert!(aplicar_base(&dotfiles, &claude_dir, "claude", "T1").is_err());

        escrever_do_perfil(
            &dotfiles,
            "claude",
            "settings-remover.json",
            r#"["statusLine"]"#,
        );
        aplicar_base(&dotfiles, &claude_dir, "claude", "T2").unwrap();
        assert_eq!(
            settings(&claude_dir),
            json!({"model":"opus","hooks":{"A":1}})
        );
    }

    #[test]
    fn remover_mantem_a_ordem_das_chaves() {
        let mut v: Value =
            serde_json::from_str(r#"{"a":1,"b":2,"c":3,"d":{"x":1,"y":2}}"#).unwrap();
        assert!(remover(&mut v, "b"));
        assert!(remover(&mut v, "d.x"));
        assert!(!remover(&mut v, "d.x"));
        assert!(!remover(&mut v, "a.b"));
        assert_eq!(
            serde_json::to_string(&v).unwrap(),
            r#"{"a":1,"c":3,"d":{"y":2}}"#
        );
    }

    #[test]
    fn aplicar_cria_links_e_mescla_settings() {
        let (dotfiles, claude_dir) = cenario("aplicar");
        aplicar_base(&dotfiles, &claude_dir, "claude", "T1").unwrap();

        assert!(estado_links(&dotfiles, &claude_dir)
            .iter()
            .all(|l| l.estado == EstadoLink::Ok));
        assert_eq!(
            settings(&claude_dir),
            json!({"statusLine":{"command":"x"},"model":"opus","hooks":{"A":1,"B":2}})
        );
        assert!(claude_dir
            .join("backups/dotfiles-T1/settings.json")
            .is_file());
    }

    #[test]
    fn segunda_aplicacao_nao_altera_nada() {
        let (dotfiles, claude_dir) = cenario("segunda");
        aplicar_base(&dotfiles, &claude_dir, "claude", "T1").unwrap();
        let log = aplicar_base(&dotfiles, &claude_dir, "claude", "T2").unwrap();
        assert!(log.iter().all(|l| l.starts_with("ok ")), "{log:?}");
        assert!(!claude_dir.join("backups/dotfiles-T2").exists());
    }

    #[test]
    fn arquivo_comum_vai_para_backup() {
        let (dotfiles, claude_dir) = cenario("backup");
        fs::write(claude_dir.join("CLAUDE.md"), "antigo").unwrap();
        assert_eq!(
            estado_links(&dotfiles, &claude_dir)[0].estado,
            EstadoLink::Arquivo
        );

        let log = aplicar_base(&dotfiles, &claude_dir, "claude", "T1").unwrap();
        assert!(log.contains(&format!(
            "backup  {}",
            claude_dir.join("CLAUDE.md").display()
        )));
        assert_eq!(
            fs::read_to_string(claude_dir.join("backups/dotfiles-T1/CLAUDE.md")).unwrap(),
            "antigo"
        );
        assert_eq!(
            fs::read_link(claude_dir.join("CLAUDE.md")).unwrap(),
            dotfiles.join("claude/CLAUDE.md")
        );
    }

    #[test]
    fn settings_ausente_e_copiado() {
        let (dotfiles, claude_dir) = cenario("copiado");
        fs::remove_file(claude_dir.join("settings.json")).unwrap();
        let diff = diff_settings(&dotfiles, &claude_dir, "claude").unwrap();
        assert!(diff
            .iter()
            .all(|d| d.maquina.is_none() && d.repositorio.is_some()));

        let log = aplicar_base(&dotfiles, &claude_dir, "claude", "T1").unwrap();
        assert!(log.last().unwrap().starts_with("copiado "));
    }

    const HUD: &str = r#"{"display":{"showTools":true}}"#;

    fn config_do_hud(claude_dir: &Path) -> PathBuf {
        claude_dir.join("plugins/claude-hud/config.json")
    }

    #[test]
    fn aplicar_copia_a_config_do_hud_como_arquivo_comum() {
        use std::os::unix::fs::PermissionsExt;
        let (dotfiles, claude_dir) = cenario("hud-copia");
        fs::write(dotfiles.join("claude/claude-hud.json"), HUD).unwrap();

        let log = aplicar_base(&dotfiles, &claude_dir, "claude", "T1").unwrap();

        let destino = config_do_hud(&claude_dir);
        assert_eq!(fs::read_to_string(&destino).unwrap(), HUD);
        // O plugin ignora config.json que seja symlink.
        assert!(!fs::symlink_metadata(&destino).unwrap().is_symlink());
        assert_eq!(
            fs::metadata(&destino).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert!(
            log.contains(&format!("copiado {}", destino.display())),
            "{log:?}"
        );
    }

    #[test]
    fn hud_igual_nao_e_reescrito_nem_vai_para_backup() {
        let (dotfiles, claude_dir) = cenario("hud-igual");
        fs::write(dotfiles.join("claude/claude-hud.json"), HUD).unwrap();
        aplicar_base(&dotfiles, &claude_dir, "claude", "T1").unwrap();

        let log = aplicar_base(&dotfiles, &claude_dir, "claude", "T2").unwrap();
        assert!(log.iter().all(|l| l.starts_with("ok ")), "{log:?}");
        assert!(!claude_dir.join("backups/dotfiles-T2").exists());
    }

    #[test]
    fn hud_diferente_vai_para_backup_e_e_substituido() {
        let (dotfiles, claude_dir) = cenario("hud-diferente");
        fs::write(dotfiles.join("claude/claude-hud.json"), HUD).unwrap();
        fs::create_dir_all(claude_dir.join("plugins/claude-hud")).unwrap();
        fs::write(config_do_hud(&claude_dir), r#"{"local":true}"#).unwrap();

        let log = aplicar_base(&dotfiles, &claude_dir, "claude", "T1").unwrap();

        assert_eq!(fs::read_to_string(config_do_hud(&claude_dir)).unwrap(), HUD);
        assert_eq!(
            fs::read_to_string(claude_dir.join("backups/dotfiles-T1/claude-hud.json")).unwrap(),
            r#"{"local":true}"#
        );
        assert!(
            log.contains(&format!("backup  {}", config_do_hud(&claude_dir).display())),
            "{log:?}"
        );
    }

    #[test]
    fn hud_que_e_symlink_vira_arquivo_comum() {
        let (dotfiles, claude_dir) = cenario("hud-symlink");
        fs::write(dotfiles.join("claude/claude-hud.json"), HUD).unwrap();
        fs::create_dir_all(claude_dir.join("plugins/claude-hud")).unwrap();
        symlink(
            dotfiles.join("claude/claude-hud.json"),
            config_do_hud(&claude_dir),
        )
        .unwrap();

        aplicar_base(&dotfiles, &claude_dir, "claude", "T1").unwrap();

        assert!(!fs::symlink_metadata(config_do_hud(&claude_dir))
            .unwrap()
            .is_symlink());
        assert_eq!(fs::read_to_string(config_do_hud(&claude_dir)).unwrap(), HUD);
    }

    #[test]
    fn sem_claude_hud_json_no_repo_nada_e_criado() {
        let (dotfiles, claude_dir) = cenario("hud-ausente");
        let log = aplicar_base(&dotfiles, &claude_dir, "claude", "T1").unwrap();
        assert!(!claude_dir.join("plugins").exists());
        assert!(log.iter().all(|l| !l.contains("claude-hud")), "{log:?}");
    }

    #[test]
    fn mesclar_como_jq() {
        let maquina = json!({"a":{"b":1,"c":[1,2]},"s":"m","so":true});
        let repo = json!({"a":{"c":[3],"d":{"e":1}},"s":"r"});
        assert_eq!(
            mesclar(&maquina, &repo),
            json!({"a":{"b":1,"c":[3],"d":{"e":1}},"s":"r","so":true})
        );
        // Objeto do repositório substitui escalar da máquina e vice-versa.
        assert_eq!(
            mesclar(&json!({"x":1}), &json!({"x":{"y":2}})),
            json!({"x":{"y":2}})
        );
        assert_eq!(
            mesclar(&json!({"x":{"y":2}}), &json!({"x":1})),
            json!({"x":1})
        );
    }

    #[test]
    fn mesclar_mantem_a_ordem_das_chaves_da_maquina() {
        // Sem a feature preserve_order do serde_json, a gravação reordenaria
        // todo o settings.json em ordem alfabética.
        let maquina: Value = serde_json::from_str(r#"{"z":1,"m":{"y":1,"b":2},"a":3}"#).unwrap();
        let repo: Value = serde_json::from_str(r#"{"m":{"b":9},"novo":0}"#).unwrap();
        assert_eq!(
            serde_json::to_string(&mesclar(&maquina, &repo)).unwrap(),
            r#"{"z":1,"m":{"y":1,"b":9},"a":3,"novo":0}"#
        );
    }

    /// Diagnóstico manual, só leitura: `cargo test -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn imprime_base_da_maquina_real() {
        let home = PathBuf::from(env::var_os("HOME").unwrap());
        let dotfiles = home.join("dotfiles");
        let claude_dir = claude_dir(&home);
        for l in estado_links(&dotfiles, &claude_dir) {
            println!("{:?} {} {:?}", l.estado, l.destino.display(), l.aponta_para);
        }
        for d in diff_settings(&dotfiles, &claude_dir, "claude").unwrap() {
            println!(
                "{} repo={:?} maquina={:?}",
                d.caminho, d.repositorio, d.maquina
            );
        }
    }
}
