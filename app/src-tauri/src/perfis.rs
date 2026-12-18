//! Perfis do Claude Code: `~/.claude` (perfil `claude`) e cada
//! `~/.claude-<sufixo>` (perfil `claude-<sufixo>`), uma conta por pasta.
//! Única porta de entrada para transformar o nome vindo da interface numa pasta.

use serde::Serialize;
use serde_json::Value;
use std::ffi::OsStr;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

const PADRAO: &str = "claude";

#[derive(Debug, Serialize, Clone, PartialEq)]
pub struct Perfil {
    pub nome: String,
    pub pasta: PathBuf,
    pub email: Option<String>,
    pub padrao: bool,
    /// Linha para o shell; `None` no perfil padrão, que não precisa de alias.
    pub alias: Option<String>,
}

/// `^[a-z0-9][a-z0-9-]{0,31}$`, sem crate de regex.
fn nome_valido(s: &str) -> bool {
    let mut caracteres = s.chars();
    let Some(primeiro) = caracteres.next() else {
        return false;
    };
    s.len() <= 32
        && (primeiro.is_ascii_lowercase() || primeiro.is_ascii_digit())
        && caracteres.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Lê só `oauthAccount.emailAddress`; qualquer falha vira "sem login".
/// O `.credentials.json`, com os tokens, nunca é lido.
fn ler_email(claude_json: &Path) -> Option<String> {
    let texto = fs::read_to_string(claude_json).ok()?;
    let valor: Value = serde_json::from_str(&texto).ok()?;
    valor
        .pointer("/oauthAccount/emailAddress")?
        .as_str()
        .map(str::to_string)
}

fn alias(sufixo: &str) -> String {
    format!("alias claude-{sufixo}='CLAUDE_CONFIG_DIR=\"$HOME/.claude-{sufixo}\" claude'")
}

pub fn listar(home: &Path) -> Vec<Perfil> {
    let mut outros: Vec<Perfil> = fs::read_dir(home)
        .map(|entradas| {
            entradas
                .filter_map(Result::ok)
                .filter_map(|entrada| {
                    let nome = entrada.file_name().to_string_lossy().into_owned();
                    let sufixo = nome.strip_prefix(".claude-")?;
                    // is_dir segue symlink: link para pasta conta como perfil.
                    if !nome_valido(sufixo) || !entrada.path().is_dir() {
                        return None;
                    }
                    let pasta = entrada.path();
                    Some(Perfil {
                        nome: format!("claude-{sufixo}"),
                        email: ler_email(&pasta.join(".claude.json")),
                        padrao: false,
                        alias: Some(alias(sufixo)),
                        pasta,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    outros.sort_by(|a, b| a.nome.cmp(&b.nome));

    // No perfil padrão o .claude.json fica na home, fora da pasta.
    let mut perfis = vec![Perfil {
        nome: PADRAO.to_string(),
        pasta: home.join(".claude"),
        email: ler_email(&home.join(".claude.json")),
        padrao: true,
        alias: None,
    }];
    perfis.extend(outros);
    perfis
}

pub fn resolver(home: &Path, nome: &str) -> Result<Perfil, String> {
    listar(home)
        .into_iter()
        .find(|p| p.nome == nome)
        .ok_or_else(|| format!("perfil desconhecido: {nome}"))
}

fn mesma_pasta(a: &Path, b: &Path) -> bool {
    a == b
        || matches!(
            (a.canonicalize(), b.canonicalize()),
            (Ok(ca), Ok(cb)) if ca == cb
        )
}

/// Variante testável de `inicial`: recebe o valor de `CLAUDE_CONFIG_DIR`.
fn inicial_com(home: &Path, config_dir: Option<&OsStr>) -> String {
    let Some(dir) = config_dir.filter(|d| !d.is_empty()) else {
        return PADRAO.to_string();
    };
    listar(home)
        .into_iter()
        .find(|p| mesma_pasta(Path::new(dir), &p.pasta))
        .map(|p| p.nome)
        .unwrap_or_else(|| PADRAO.to_string())
}

/// Perfil selecionado ao abrir o app: o do `CLAUDE_CONFIG_DIR` do processo,
/// quando ele aponta para um perfil conhecido, ou `claude`.
pub fn inicial(home: &Path) -> String {
    inicial_com(home, std::env::var_os("CLAUDE_CONFIG_DIR").as_deref())
}

/// `nome` é só o sufixo (`freela` cria `~/.claude-freela`). Se a base falhar,
/// a pasta fica: o usuário reaplica a base pela tela Base.
pub fn criar(
    home: &Path,
    dotfiles: &Path,
    nome: &str,
    agora: &str,
) -> Result<(Perfil, Vec<String>), String> {
    if !nome_valido(nome) {
        return Err(format!(
            "nome inválido: {nome:?} (use até 32 letras minúsculas, dígitos ou hífens, \
             começando com letra ou dígito)"
        ));
    }
    // Sem o repositório a base criaria links quebrados num perfil já criado.
    if !dotfiles.join("claude").is_dir() {
        return Err(format!(
            "{} não encontrado; clone o dotfiles antes de criar perfis",
            dotfiles.display()
        ));
    }
    let pasta = home.join(format!(".claude-{nome}"));
    // create_dir, não create_dir_all: pasta existente vira erro sem ser tocada.
    match fs::create_dir(&pasta) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            return Err(format!("{} já existe", pasta.display()));
        }
        Err(e) => return Err(format!("{}: {e}", pasta.display())),
    }
    // Mesma permissão que o Claude Code usa na pasta de configuração.
    fs::set_permissions(&pasta, fs::Permissions::from_mode(0o700))
        .map_err(|e| format!("{}: {e}", pasta.display()))?;
    let nome_perfil = format!("claude-{nome}");
    let log = crate::base::aplicar_base(dotfiles, &pasta, &nome_perfil, agora)?;
    let perfil = resolver(home, &nome_perfil)?;
    Ok((perfil, log))
}

/// Script para o terminal de login. O nome do perfil já passou por
/// `nome_valido`, então a pasta não tem aspas simples.
pub fn script_login(p: &Perfil) -> String {
    if p.padrao {
        "env -u CLAUDE_CONFIG_DIR claude".to_string()
    } else {
        format!("CLAUDE_CONFIG_DIR='{}' claude", p.pasta.display())
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::env;
    use std::os::unix::fs::symlink;

    fn pasta_temporaria(nome: &str) -> PathBuf {
        let pasta = env::temp_dir().join(format!("dotfiles-perfis-{nome}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&pasta);
        fs::create_dir_all(&pasta).unwrap();
        pasta
    }

    fn escrever(caminho: &Path, texto: &str) {
        fs::create_dir_all(caminho.parent().unwrap()).unwrap();
        fs::write(caminho, texto).unwrap();
    }

    /// Repositório falso com o mínimo que a base espera.
    fn dotfiles_falso(raiz: &Path) -> PathBuf {
        let dotfiles = raiz.join("dotfiles");
        let src = dotfiles.join("claude");
        for pasta in ["rules", "agents", "output-styles", "skills/exemplo"] {
            fs::create_dir_all(src.join(pasta)).unwrap();
        }
        fs::write(src.join("CLAUDE.md"), "x").unwrap();
        fs::write(src.join("RTK.md"), "x").unwrap();
        fs::write(src.join("settings.json"), r#"{"model":"opus"}"#).unwrap();
        dotfiles
    }

    fn nomes(perfis: &[Perfil]) -> Vec<&str> {
        perfis.iter().map(|p| p.nome.as_str()).collect()
    }

    #[test]
    fn lista_padrao_primeiro_e_filtra_o_resto() {
        let home = pasta_temporaria("listar");
        for pasta in [".claude-3", ".claude-1", ".claudeX", ".claude-Maiusculo"] {
            fs::create_dir_all(home.join(pasta)).unwrap();
        }
        fs::write(home.join(".claude-backup.json"), "{}").unwrap();
        // Symlink para pasta também é perfil.
        let real = pasta_temporaria("listar-real");
        symlink(&real, home.join(".claude-link")).unwrap();

        // O padrão entra mesmo sem a pasta ~/.claude existir.
        let perfis = listar(&home);
        assert_eq!(
            nomes(&perfis),
            vec!["claude", "claude-1", "claude-3", "claude-link"]
        );
        assert!(perfis[0].padrao);
        assert_eq!(perfis[0].pasta, home.join(".claude"));
        assert!(perfis[1..].iter().all(|p| !p.padrao));
        assert_eq!(perfis[1].pasta, home.join(".claude-1"));
    }

    #[test]
    fn resolver_so_aceita_nome_listado() {
        let home = pasta_temporaria("resolver");
        fs::create_dir_all(home.join(".claude-1")).unwrap();
        assert_eq!(resolver(&home, "claude-1").unwrap().nome, "claude-1");
        assert!(resolver(&home, "claude").unwrap().padrao);
        assert_eq!(
            resolver(&home, "claude-9").unwrap_err(),
            "perfil desconhecido: claude-9"
        );
        assert_eq!(
            resolver(&home, "../etc").unwrap_err(),
            "perfil desconhecido: ../etc"
        );
        assert!(resolver(&home, &home.join(".claude-1").to_string_lossy()).is_err());
    }

    #[test]
    fn email_vem_do_claude_json_de_cada_perfil() {
        let home = pasta_temporaria("email");
        escrever(
            &home.join(".claude.json"),
            r#"{"oauthAccount":{"emailAddress":"trabalho@exemplo.com"}}"#,
        );
        escrever(
            &home.join(".claude-1/.claude.json"),
            r#"{"oauthAccount":{"emailAddress":"pessoal@exemplo.com"}}"#,
        );
        // Sem .claude.json, JSON inválido e sem oauthAccount: sem login.
        fs::create_dir_all(home.join(".claude-2")).unwrap();
        escrever(&home.join(".claude-3/.claude.json"), "{inválido");
        escrever(&home.join(".claude-4/.claude.json"), r#"{"outro":1}"#);
        // O e-mail não pode vir do arquivo de credenciais.
        escrever(
            &home.join(".claude-2/.credentials.json"),
            r#"{"oauthAccount":{"emailAddress":"nao@exemplo.com"}}"#,
        );

        let emails: Vec<(String, Option<String>)> = listar(&home)
            .into_iter()
            .map(|p| (p.nome, p.email))
            .collect();
        assert_eq!(
            emails,
            vec![
                ("claude".into(), Some("trabalho@exemplo.com".into())),
                ("claude-1".into(), Some("pessoal@exemplo.com".into())),
                ("claude-2".into(), None),
                ("claude-3".into(), None),
                ("claude-4".into(), None),
            ]
        );
    }

    #[test]
    fn nome_valido_segue_a_regra() {
        for valido in ["1", "freela", "a-b", "0x", &"a".repeat(32)] {
            assert!(nome_valido(valido), "{valido}");
        }
        for invalido in [
            "",
            "Meu Perfil",
            "a/b",
            "-a",
            "a_b",
            "..",
            "é",
            &"a".repeat(33),
        ] {
            assert!(!nome_valido(invalido), "{invalido}");
        }
    }

    #[test]
    fn criar_recusa_nome_invalido_sem_criar_nada() {
        let raiz = pasta_temporaria("criar-invalido");
        let home = raiz.join("home");
        fs::create_dir_all(&home).unwrap();
        let dotfiles = dotfiles_falso(&raiz);
        for nome in ["Meu Perfil", "a/b", "", &"a".repeat(33)] {
            let erro = criar(&home, &dotfiles, nome, "T1").unwrap_err();
            assert!(erro.starts_with("nome inválido"), "{erro}");
        }
        let erro = criar(&home, &raiz.join("sem-dotfiles"), "freela", "T1").unwrap_err();
        assert!(erro.contains("clone o dotfiles"), "{erro}");
        assert_eq!(fs::read_dir(&home).unwrap().count(), 0);
    }

    #[test]
    fn criar_nao_toca_pasta_existente() {
        let raiz = pasta_temporaria("criar-existente");
        let home = raiz.join("home");
        escrever(&home.join(".claude-1/settings.json"), "meu");
        let dotfiles = dotfiles_falso(&raiz);

        let erro = criar(&home, &dotfiles, "1", "T1").unwrap_err();
        assert!(erro.contains("já existe"), "{erro}");
        assert_eq!(
            fs::read_to_string(home.join(".claude-1/settings.json")).unwrap(),
            "meu"
        );
        assert_eq!(fs::read_dir(home.join(".claude-1")).unwrap().count(), 1);
    }

    #[test]
    fn criar_aplica_a_base_na_pasta_nova() {
        let raiz = pasta_temporaria("criar");
        let home = raiz.join("home");
        fs::create_dir_all(&home).unwrap();
        let dotfiles = dotfiles_falso(&raiz);

        let (perfil, log) = criar(&home, &dotfiles, "freela", "T1").unwrap();
        let pasta = home.join(".claude-freela");
        assert_eq!(perfil.nome, "claude-freela");
        assert_eq!(perfil.pasta, pasta);
        assert_eq!(perfil.email, None);
        assert!(!log.is_empty());
        assert_eq!(
            fs::metadata(&pasta).unwrap().permissions().mode() & 0o777,
            0o700
        );
        assert_eq!(
            fs::read_link(pasta.join("CLAUDE.md")).unwrap(),
            dotfiles.join("claude/CLAUDE.md")
        );
        assert_eq!(
            fs::read_link(pasta.join("skills/exemplo")).unwrap(),
            dotfiles.join("claude/skills/exemplo")
        );
        // Comparado como JSON: a base grava o settings formatado (pode somar a
        // sobreposição do perfil), então os bytes não são os do repositório.
        assert_eq!(
            serde_json::from_str::<Value>(
                &fs::read_to_string(pasta.join("settings.json")).unwrap()
            )
            .unwrap(),
            serde_json::json!({"model":"opus"})
        );
        assert_eq!(nomes(&listar(&home)), vec!["claude", "claude-freela"]);
    }

    #[test]
    fn alias_e_script_login_com_texto_exato() {
        let home = pasta_temporaria("alias");
        fs::create_dir_all(home.join(".claude-freela")).unwrap();
        let perfis = listar(&home);

        assert_eq!(perfis[0].alias, None);
        assert_eq!(script_login(&perfis[0]), "env -u CLAUDE_CONFIG_DIR claude");
        assert_eq!(
            perfis[1].alias.as_deref(),
            Some(r#"alias claude-freela='CLAUDE_CONFIG_DIR="$HOME/.claude-freela" claude'"#)
        );
        assert_eq!(
            script_login(&perfis[1]),
            format!(
                "CLAUDE_CONFIG_DIR='{}' claude",
                home.join(".claude-freela").display()
            )
        );
    }

    #[test]
    fn inicial_segue_claude_config_dir() {
        let home = pasta_temporaria("inicial");
        fs::create_dir_all(home.join(".claude-1")).unwrap();
        let pasta = home.join(".claude-1");
        let inicial = |valor: Option<&Path>| inicial_com(&home, valor.map(Path::as_os_str));

        assert_eq!(inicial(None), "claude");
        assert_eq!(inicial(Some(Path::new(""))), "claude");
        assert_eq!(inicial(Some(&pasta)), "claude-1");
        // Barra final e `..` casam pela forma canônica.
        assert_eq!(inicial(Some(&home.join(".claude-1/"))), "claude-1");
        assert_eq!(
            inicial(Some(&home.join(".claude-1/../.claude-1"))),
            "claude-1"
        );
        assert_eq!(inicial(Some(&home.join(".claude"))), "claude");
        assert_eq!(inicial(Some(&home.join(".claude-9"))), "claude");
        assert_eq!(inicial(Some(Path::new("/outro/lugar"))), "claude");
    }
}
