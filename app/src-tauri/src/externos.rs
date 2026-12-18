//! Packs externos: plugins de outros marketplaces, cadastrados só nesta máquina.
//!
//! O cadastro fica fora do repositório de propósito: packs de trabalho não
//! podem deixar rastro (nome, URL) nos dotfiles versionados.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct MarketplaceExterno {
    pub nome: String,
    pub url: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct PackExterno {
    pub nome: String,
    #[serde(default)]
    pub descricao: String,
    pub marketplace: MarketplaceExterno,
    pub plugin: String,
}

impl PackExterno {
    pub fn id_plugin(&self) -> String {
        format!("{}@{}", self.plugin, self.marketplace.nome)
    }
}

#[derive(Serialize, Deserialize, Default)]
struct Arquivo {
    packs: Vec<PackExterno>,
}

pub fn caminho(home: &Path) -> PathBuf {
    let config = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => home.join(".config"),
    };
    config.join("dotfiles/packs-externos.json")
}

fn ler(arquivo: &Path) -> Result<Arquivo, String> {
    match fs::read_to_string(arquivo) {
        Ok(texto) => {
            serde_json::from_str(&texto).map_err(|e| format!("{} inválido: {e}", arquivo.display()))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Arquivo::default()),
        Err(e) => Err(format!("{}: {e}", arquivo.display())),
    }
}

fn gravar(arquivo: &Path, conteudo: &Arquivo) -> Result<(), String> {
    if let Some(pasta) = arquivo.parent() {
        fs::create_dir_all(pasta).map_err(|e| format!("{}: {e}", pasta.display()))?;
    }
    let mut texto = serde_json::to_string_pretty(conteudo).map_err(|e| e.to_string())?;
    texto.push('\n');
    fs::write(arquivo, texto).map_err(|e| format!("{}: {e}", arquivo.display()))
}

pub fn listar(arquivo: &Path) -> Result<Vec<PackExterno>, String> {
    ler(arquivo).map(|a| a.packs)
}

fn kebab(valor: &str) -> bool {
    !valor.is_empty()
        && valor.split('-').all(|parte| {
            !parte.is_empty() && parte.chars().all(|c| matches!(c, 'a'..='z' | '0'..='9'))
        })
}

fn validar(entrada: &PackExterno) -> Result<(), String> {
    for (campo, valor) in [
        ("nome", &entrada.nome),
        ("marketplace.nome", &entrada.marketplace.nome),
        ("plugin", &entrada.plugin),
    ] {
        if !kebab(valor) {
            return Err(format!(
                "{campo} deve estar em kebab-case (a-z, 0-9 e hífen): {valor:?}"
            ));
        }
    }
    let url = &entrada.marketplace.url;
    if !(url.starts_with("https://") || url.starts_with("git@"))
        || url.chars().any(char::is_whitespace)
    {
        return Err(
            "url do marketplace deve começar com https:// ou git@ e não ter espaços".into(),
        );
    }
    Ok(())
}

/// `internos` são os nomes dos packs do repositório, que um externo não pode repetir.
pub fn adicionar(arquivo: &Path, entrada: PackExterno, internos: &[String]) -> Result<(), String> {
    validar(&entrada)?;
    // Ler antes de qualquer gravação: JSON inválido aborta sem sobrescrever.
    let mut conteudo = ler(arquivo)?;
    if internos.contains(&entrada.nome) || conteudo.packs.iter().any(|p| p.nome == entrada.nome) {
        return Err(format!("já existe um pack chamado {}", entrada.nome));
    }
    conteudo.packs.push(entrada);
    gravar(arquivo, &conteudo)
}

pub fn remover(arquivo: &Path, nome: &str) -> Result<(), String> {
    let mut conteudo = ler(arquivo)?;
    let antes = conteudo.packs.len();
    conteudo.packs.retain(|p| p.nome != nome);
    if conteudo.packs.len() == antes {
        return Err(format!("pack externo desconhecido: {nome}"));
    }
    gravar(arquivo, &conteudo)
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;
    use std::env;

    fn pasta_temporaria(nome: &str) -> PathBuf {
        let pasta =
            env::temp_dir().join(format!("dotfiles-externos-{nome}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&pasta);
        fs::create_dir_all(&pasta).unwrap();
        pasta
    }

    pub(crate) fn exemplo(nome: &str) -> PackExterno {
        PackExterno {
            nome: nome.to_string(),
            descricao: "Handbook do time".to_string(),
            marketplace: MarketplaceExterno {
                nome: "empresa-exemplo".to_string(),
                url: "https://git.exemplo.com/time/handbook.git".to_string(),
            },
            plugin: "handbook".to_string(),
        }
    }

    #[test]
    fn ausente_e_lista_vazia() {
        let pasta = pasta_temporaria("ausente");
        assert!(listar(&pasta.join("nao-existe.json")).unwrap().is_empty());
    }

    #[test]
    fn adiciona_lista_e_remove() {
        let arquivo = pasta_temporaria("crud").join("sub/packs-externos.json");
        adicionar(&arquivo, exemplo("work-x"), &[]).unwrap();
        adicionar(&arquivo, exemplo("work-y"), &[]).unwrap();
        let packs = listar(&arquivo).unwrap();
        assert_eq!(packs, vec![exemplo("work-x"), exemplo("work-y")]);
        assert_eq!(packs[0].id_plugin(), "handbook@empresa-exemplo");
        assert!(fs::read_to_string(&arquivo)
            .unwrap()
            .contains("\n  \"packs\""));

        remover(&arquivo, "work-x").unwrap();
        assert_eq!(listar(&arquivo).unwrap(), vec![exemplo("work-y")]);
        assert!(remover(&arquivo, "work-x").is_err());
    }

    #[test]
    fn rejeita_kebab_invalido() {
        let arquivo = pasta_temporaria("kebab").join("p.json");
        for nome in ["", "Work", "work_x", "-work", "work-", "work--x", "wörk"] {
            assert!(adicionar(&arquivo, exemplo(nome), &[]).is_err(), "{nome:?}");
        }
        let mut e = exemplo("ok");
        e.marketplace.nome = "Empresa".into();
        assert!(adicionar(&arquivo, e, &[])
            .unwrap_err()
            .contains("marketplace.nome"));
        let mut e = exemplo("ok");
        e.plugin = "hand book".into();
        assert!(adicionar(&arquivo, e, &[]).unwrap_err().contains("plugin"));
        assert!(!arquivo.exists());
    }

    #[test]
    fn rejeita_url_invalida() {
        let arquivo = pasta_temporaria("url").join("p.json");
        for url in [
            "http://git.exemplo.com/x.git",
            "ftp://x",
            "https://git.exemplo.com/a b.git",
            "",
        ] {
            let mut e = exemplo("work-x");
            e.marketplace.url = url.into();
            assert!(adicionar(&arquivo, e, &[]).is_err(), "{url:?}");
        }
        let mut e = exemplo("work-x");
        e.marketplace.url = "git@git.exemplo.com:time/handbook.git".into();
        assert!(adicionar(&arquivo, e, &[]).is_ok());
    }

    #[test]
    fn rejeita_nome_repetido() {
        let arquivo = pasta_temporaria("repetido").join("p.json");
        let erro = adicionar(&arquivo, exemplo("gamedev"), &["gamedev".into()]).unwrap_err();
        assert!(erro.contains("já existe"), "{erro}");
        adicionar(&arquivo, exemplo("work-x"), &[]).unwrap();
        let erro = adicionar(&arquivo, exemplo("work-x"), &[]).unwrap_err();
        assert!(erro.contains("já existe"), "{erro}");
    }

    #[test]
    fn json_invalido_nao_e_sobrescrito() {
        let arquivo = pasta_temporaria("invalido").join("p.json");
        fs::write(&arquivo, "{inválido").unwrap();
        assert!(listar(&arquivo).unwrap_err().contains("inválido"));
        assert!(adicionar(&arquivo, exemplo("work-x"), &[]).is_err());
        assert!(remover(&arquivo, "work-x").is_err());
        assert_eq!(fs::read_to_string(&arquivo).unwrap(), "{inválido");
    }
}
