//! Ações da tela Máquina. A interface manda só (item, ação); o comando sai
//! sempre das tabelas daqui, nunca de texto vindo da interface.

use serde::Serialize;
use std::collections::HashSet;
use std::path::Path;
use std::process::Command;

use crate::maquina::{localizar, Checagem, SkillTerceiro, Status};
use crate::packs::{Pacotes, Requisito};

const INSTALADOR_CLAUDE: &str = "curl -fsSL https://claude.ai/install.sh | bash";
const INSTALADOR_RTK: &str =
    "curl -fsSL https://raw.githubusercontent.com/rtk-ai/rtk/refs/heads/master/install.sh | sh";

const ACOES_CONHECIDAS: [&str; 5] = ["instalar", "atualizar", "entrar", "sair", "clonar"];

#[derive(Debug, Serialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Modo {
    App,
    Terminal,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Execucao {
    /// argv rodado dentro do app, sem shell.
    App(Vec<String>),
    /// argv aberto num terminal (interativo ou pede senha de sudo).
    Terminal(Vec<String>),
    Clonar,
    /// Sem como executar nesta máquina; o texto é a instrução manual.
    Manual(String),
}

#[derive(Debug, Serialize, Clone, PartialEq)]
pub struct Acao {
    pub id: &'static str,
    pub rotulo: &'static str,
    pub modo: Modo,
    pub confirmar: bool,
    #[serde(skip)]
    pub execucao: Execucao,
}

#[derive(Debug, Serialize)]
pub struct Resultado {
    pub modo: Modo,
    pub log: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gerenciador {
    Pacman,
    Apt,
    Dnf,
}

/// Recebe os executáveis disponíveis na máquina. O pacman vem primeiro porque
/// no BigLinux/Manjaro `apt` e `dnf` existem como adaptadores do pacman.
pub fn detectar_gerenciador(disponiveis: &[&str]) -> Option<Gerenciador> {
    [
        ("pacman", Gerenciador::Pacman),
        ("apt-get", Gerenciador::Apt),
        ("dnf", Gerenciador::Dnf),
    ]
    .into_iter()
    .find(|(nome, _)| disponiveis.contains(nome))
    .map(|(_, g)| g)
}

pub fn gerenciador_da_maquina(home: &Path) -> Option<Gerenciador> {
    let disponiveis: Vec<&str> = ["pacman", "apt-get", "dnf"]
        .into_iter()
        .filter(|nome| localizar(nome, home).is_some())
        .collect();
    detectar_gerenciador(&disponiveis)
}

/// Gerenciador da máquina e pacotes com atualização pendente, lidos uma vez
/// por checagem. `pendentes` None = não deu para saber.
#[derive(Debug, Clone, Default)]
pub struct Sistema {
    pub gerenciador: Option<Gerenciador>,
    pub pendentes: Option<HashSet<String>>,
}

impl Sistema {
    pub fn pendente(&self, pacote: &str) -> bool {
        self.pendentes.as_ref().is_some_and(|p| p.contains(pacote))
    }
}

/// `checkupdates`: linhas `pkg antiga -> nova`; sai com 2 quando não há nada.
pub fn ler_checkupdates(codigo: Option<i32>, saida: &str) -> Option<HashSet<String>> {
    match codigo {
        Some(0) => Some(primeira_palavra(saida, |l| Some(l))),
        Some(2) => Some(HashSet::new()),
        _ => None,
    }
}

/// `apt list --upgradable`: linhas `pkg/suite versao arch [...]`, após "Listing...".
pub fn ler_apt_upgradable(sucesso: bool, saida: &str) -> Option<HashSet<String>> {
    if !sucesso {
        return None;
    }
    Some(
        saida
            .lines()
            .filter(|l| !l.starts_with("Listing"))
            .filter_map(|l| l.split_once('/').map(|(pkg, _)| pkg.trim().to_string()))
            .filter(|p| !p.is_empty())
            .collect(),
    )
}

/// `dnf check-update -q`: sai com 100 quando há atualizações; linhas
/// `pkg.arch versao repo`, e o nome é o que vem antes do último ponto.
pub fn ler_dnf_check_update(codigo: Option<i32>, saida: &str) -> Option<HashSet<String>> {
    match codigo {
        Some(100) => Some(primeira_palavra(saida, |p| {
            p.rsplit_once('.').map(|(n, _)| n)
        })),
        Some(0) => Some(HashSet::new()),
        _ => None,
    }
}

fn primeira_palavra(saida: &str, nome: impl Fn(&str) -> Option<&str>) -> HashSet<String> {
    saida
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .filter_map(nome)
        .map(str::to_string)
        .collect()
}

pub fn pendentes_da_maquina(gerenciador: Gerenciador, home: &Path) -> Option<HashSet<String>> {
    let (comando, args): (&str, &[&str]) = match gerenciador {
        Gerenciador::Pacman => ("checkupdates", &[]),
        Gerenciador::Apt => ("apt", &["list", "--upgradable"]),
        Gerenciador::Dnf => ("dnf", &["check-update", "-q"]),
    };
    let executavel = localizar(comando, home)?;
    let saida = Command::new(executavel).args(args).output().ok()?;
    let codigo = saida.status.code();
    let texto = String::from_utf8_lossy(&saida.stdout);
    match gerenciador {
        Gerenciador::Pacman => ler_checkupdates(codigo, &texto),
        Gerenciador::Apt => ler_apt_upgradable(saida.status.success(), &texto),
        Gerenciador::Dnf => ler_dnf_check_update(codigo, &texto),
    }
}

pub fn sistema_da_maquina(home: &Path) -> Sistema {
    let gerenciador = gerenciador_da_maquina(home);
    Sistema {
        gerenciador,
        pendentes: gerenciador.and_then(|g| pendentes_da_maquina(g, home)),
    }
}

pub fn comando_pacote(gerenciador: Gerenciador, pacote: &str, atualizar: bool) -> Vec<String> {
    let args: &[&str] = match (gerenciador, atualizar) {
        (Gerenciador::Pacman, false) => &["sudo", "pacman", "-S", "--needed"],
        // No Arch atualizar um pacote isolado é atualização parcial (não
        // suportada): atualiza o sistema todo, sem nome de pacote.
        (Gerenciador::Pacman, true) => return argv(&["sudo", "pacman", "-Syu"]),
        (Gerenciador::Apt, false) => &["sudo", "apt-get", "install", "-y"],
        (Gerenciador::Apt, true) => &["sudo", "apt-get", "install", "--only-upgrade", "-y"],
        (Gerenciador::Dnf, false) => &["sudo", "dnf", "install", "-y"],
        (Gerenciador::Dnf, true) => &["sudo", "dnf", "upgrade", "-y"],
    };
    let mut argv: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    argv.push(pacote.to_string());
    argv
}

fn pacote_da_base(item: &str, gerenciador: Gerenciador) -> &'static str {
    match (item, gerenciador) {
        ("gh", Gerenciador::Pacman) => "github-cli",
        ("gh", _) => "gh",
        _ => "git",
    }
}

fn argv(partes: &[&str]) -> Vec<String> {
    partes.iter().map(|p| p.to_string()).collect()
}

fn acao(id: &'static str, modo: Modo, execucao: Execucao) -> Acao {
    let rotulo = match (id, &modo) {
        ("instalar", _) => "Instalar",
        // No app (Claude Code, RTK, Roslyn, repositório) o botão aparece sempre
        // e o próprio comando descobre se há versão nova.
        ("atualizar", Modo::App) => "Verificar atualização",
        ("atualizar", _) => "Atualizar",
        ("entrar", _) => "Entrar",
        ("sair", _) => "Sair",
        _ => "Clonar",
    };
    Acao {
        id,
        rotulo,
        modo,
        confirmar: false,
        execucao,
    }
}

/// Instalado, só oferece atualizar quando o pacote tem versão nova pendente;
/// faltando, oferece instalar (ou a instrução manual).
fn acoes_pacote(
    instalado: bool,
    pacote: Option<&str>,
    sistema: &Sistema,
    ajuda: &str,
) -> Vec<Acao> {
    if instalado {
        return match (sistema.gerenciador, pacote) {
            (Some(g), Some(p)) if sistema.pendente(p) => {
                let mut a = acao(
                    "atualizar",
                    Modo::Terminal,
                    Execucao::Terminal(comando_pacote(g, p, true)),
                );
                if g == Gerenciador::Pacman {
                    a.rotulo = "Atualizar sistema";
                    a.confirmar = true;
                }
                vec![a]
            }
            _ => vec![],
        };
    }
    let execucao = match (sistema.gerenciador, pacote) {
        (Some(g), Some(p)) => Execucao::Terminal(comando_pacote(g, p, false)),
        (None, _) => Execucao::Manual(format!(
            "nenhum gerenciador de pacotes conhecido (pacman, apt-get, dnf); {ajuda}"
        )),
        (Some(_), None) => Execucao::Manual(ajuda.to_string()),
    };
    vec![acao("instalar", Modo::Terminal, execucao)]
}

/// Pacote do gerenciador da máquina que corresponde ao item da base, se houver.
pub fn pacote_base(item: &str, sistema: &Sistema) -> Option<&'static str> {
    match item {
        "git" | "gh" => sistema.gerenciador.map(|g| pacote_da_base(item, g)),
        _ => None,
    }
}

/// Tabela das ações dos itens da base, conforme o estado do item.
pub fn acoes_base(item: &str, status: &Status, sistema: &Sistema, home: &Path) -> Vec<Acao> {
    let ok = *status == Status::Ok;
    match item {
        "git" | "gh" => {
            let ajuda = format!("instale {item} manualmente");
            acoes_pacote(ok, pacote_base(item, sistema), sistema, &ajuda)
        }
        "gh-login" if ok => vec![acao(
            "sair",
            Modo::Terminal,
            Execucao::Terminal(argv(&["gh", "auth", "logout", "-h", "github.com"])),
        )],
        "gh-login" => vec![acao(
            "entrar",
            Modo::Terminal,
            Execucao::Terminal(argv(&["gh", "auth", "login"])),
        )],
        "repositorio" if ok => {
            let dotfiles = home.join("dotfiles").to_string_lossy().into_owned();
            vec![acao(
                "atualizar",
                Modo::App,
                Execucao::App(argv(&["git", "-C", &dotfiles, "pull", "--ff-only"])),
            )]
        }
        "repositorio" => vec![acao("clonar", Modo::App, Execucao::Clonar)],
        "claude" if ok => vec![acao(
            "atualizar",
            Modo::App,
            Execucao::App(argv(&["claude", "update"])),
        )],
        "claude" => vec![acao(
            "instalar",
            Modo::App,
            Execucao::App(argv(&["bash", "-c", INSTALADOR_CLAUDE])),
        )],
        "claude-conta" if ok => vec![Acao {
            confirmar: true,
            ..acao(
                "sair",
                Modo::App,
                Execucao::App(argv(&["claude", "auth", "logout"])),
            )
        }],
        "claude-conta" => vec![acao(
            "entrar",
            Modo::Terminal,
            Execucao::Terminal(argv(&["claude", "auth", "login"])),
        )],
        // O instalador do RTK também serve para atualizar.
        "rtk" => vec![acao(
            if ok { "atualizar" } else { "instalar" },
            Modo::App,
            Execucao::App(argv(&["bash", "-c", INSTALADOR_RTK])),
        )],
        _ => vec![],
    }
}

fn pacote_do_requisito(pacotes: &Pacotes, gerenciador: Gerenciador) -> Option<&str> {
    match gerenciador {
        Gerenciador::Pacman => pacotes.pacman.as_deref(),
        Gerenciador::Apt => pacotes.apt.as_deref(),
        Gerenciador::Dnf => pacotes.dnf.as_deref(),
    }
}

/// Ações de um pré-requisito de pack: `instalar`/`atualizar` (argv, no app)
/// têm prioridade sobre `pacotes` (gerenciador, no terminal).
pub fn acoes_requisito(requisito: &Requisito, sistema: &Sistema) -> Vec<Acao> {
    let (id, argv) = if requisito.instalado {
        ("atualizar", &requisito.atualizar)
    } else {
        ("instalar", &requisito.instalar)
    };
    if let Some(argv) = argv {
        return vec![acao(id, Modo::App, Execucao::App(argv.clone()))];
    }
    match &requisito.pacotes {
        Some(_) => acoes_pacote(
            requisito.instalado,
            pacote_requisito(requisito, sistema),
            sistema,
            &requisito.ajuda,
        ),
        None => vec![],
    }
}

/// Pacote do requisito para o gerenciador da máquina, se houver.
pub fn pacote_requisito<'a>(requisito: &'a Requisito, sistema: &Sistema) -> Option<&'a str> {
    let pacotes = requisito.pacotes.as_ref()?;
    pacote_do_requisito(pacotes, sistema.gerenciador?)
}

/// Ações de uma skill de terceiros. `skills add` reinstala a versão atual,
/// então o mesmo comando serve para instalar e atualizar.
pub fn acoes_skill(skill: &SkillTerceiro, instalada: bool, tem_npx: bool) -> Vec<Acao> {
    let id = if instalada { "atualizar" } else { "instalar" };
    let execucao = if tem_npx {
        Execucao::App(argv(&[
            "npx",
            "-y",
            "skills",
            "add",
            &skill.repositorio,
            "-g",
            "-a",
            "claude-code",
            "-s",
            &skill.nome,
            "-y",
        ]))
    } else {
        Execucao::Manual("instale o Node.js (npx) e tente de novo".to_string())
    };
    vec![acao(id, Modo::App, execucao)]
}

/// Acha a ação pedida entre as que a checagem atual oferece.
pub fn resolver<'a>(checagens: &'a [Checagem], item: &str, acao: &str) -> Result<&'a Acao, String> {
    let checagem = checagens
        .iter()
        .find(|c| c.id == item)
        .ok_or_else(|| format!("item desconhecido: {item}"))?;
    if !ACOES_CONHECIDAS.contains(&acao) {
        return Err(format!("ação desconhecida: {acao}"));
    }
    checagem
        .acoes
        .iter()
        .find(|a| a.id == acao)
        .ok_or_else(|| format!("ação {acao} indisponível para {item} no estado atual"))
}

/// Junta argv num script de shell com aspas simples onde preciso.
fn script(argv: &[String]) -> String {
    argv.iter()
        .map(|arg| {
            let seguro = !arg.is_empty()
                && arg
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-_./=:@".contains(c));
            if seguro {
                arg.clone()
            } else {
                format!("'{}'", arg.replace('\'', r"'\''"))
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn rodar_argv(home: &Path, argv: &[String]) -> Result<Vec<String>, String> {
    let (primeiro, resto) = argv.split_first().ok_or("comando vazio")?;
    let executavel =
        localizar(primeiro, home).ok_or_else(|| format!("{primeiro} não instalado"))?;
    let args: Vec<&str> = resto.iter().map(String::as_str).collect();
    crate::packs::rodar(&executavel, &args, None)
}

pub fn executar(home: &Path, acao: &Acao) -> Result<Resultado, String> {
    let log = match &acao.execucao {
        Execucao::App(argv) => rodar_argv(home, argv)?,
        Execucao::Terminal(argv) => {
            let script = script(argv);
            crate::base::abrir_terminal(home, &script)?;
            vec![format!("aberto no terminal: {script}")]
        }
        Execucao::Clonar => vec![crate::base::clonar(home)?],
        Execucao::Manual(instrucao) => return Err(instrucao.clone()),
    };
    Ok(Resultado {
        modo: acao.modo,
        log,
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::path::PathBuf;

    fn requisito(instalado: bool) -> Requisito {
        Requisito {
            id: "r".into(),
            nome: "R".into(),
            comando: "r".into(),
            instalar: None,
            atualizar: None,
            pacotes: None,
            ajuda: "instale R".into(),
            versao_nuget: None,
            instalado,
        }
    }

    #[test]
    fn pacman_ganha_dos_adaptadores() {
        assert_eq!(
            detectar_gerenciador(&["dnf", "apt-get", "pacman"]),
            Some(Gerenciador::Pacman)
        );
        assert_eq!(detectar_gerenciador(&["apt-get"]), Some(Gerenciador::Apt));
        assert_eq!(detectar_gerenciador(&["dnf"]), Some(Gerenciador::Dnf));
        assert_eq!(detectar_gerenciador(&[]), None);
    }

    fn terminal(acoes: &[Acao]) -> String {
        match &acoes[0].execucao {
            Execucao::Terminal(argv) => argv.join(" "),
            outra => panic!("esperava terminal: {outra:?}"),
        }
    }

    fn sistema(g: Gerenciador, pendentes: &[&str]) -> Sistema {
        Sistema {
            gerenciador: Some(g),
            pendentes: Some(pendentes.iter().map(|p| p.to_string()).collect()),
        }
    }

    #[test]
    fn comando_de_git_e_gh_por_gerenciador() {
        let home = PathBuf::from("/h");
        let caso = |item, status, g| {
            terminal(&acoes_base(
                item,
                &status,
                &sistema(g, &["git", "gh", "github-cli"]),
                &home,
            ))
        };
        assert_eq!(
            caso("git", Status::Falta, Gerenciador::Pacman),
            "sudo pacman -S --needed git"
        );
        assert_eq!(
            caso("gh", Status::Ok, Gerenciador::Pacman),
            "sudo pacman -Syu"
        );
        assert_eq!(
            caso("gh", Status::Falta, Gerenciador::Apt),
            "sudo apt-get install -y gh"
        );
        assert_eq!(
            caso("git", Status::Ok, Gerenciador::Apt),
            "sudo apt-get install --only-upgrade -y git"
        );
        assert_eq!(
            caso("gh", Status::Falta, Gerenciador::Dnf),
            "sudo dnf install -y gh"
        );
        assert_eq!(
            caso("git", Status::Ok, Gerenciador::Dnf),
            "sudo dnf upgrade -y git"
        );
        let sem = acoes_base("git", &Status::Falta, &Sistema::default(), &home);
        assert!(matches!(&sem[0].execucao, Execucao::Manual(m) if m.contains("manualmente")));
    }

    #[test]
    fn pacman_atualiza_o_sistema_todo_com_confirmacao() {
        let home = PathBuf::from("/h");
        let acoes = acoes_base(
            "git",
            &Status::Ok,
            &sistema(Gerenciador::Pacman, &["git"]),
            &home,
        );
        assert_eq!(acoes[0].rotulo, "Atualizar sistema");
        assert!(acoes[0].confirmar);
        let apt = acoes_base(
            "git",
            &Status::Ok,
            &sistema(Gerenciador::Apt, &["git"]),
            &home,
        );
        assert_eq!(apt[0].rotulo, "Atualizar");
        assert!(!apt[0].confirmar);
    }

    #[test]
    fn atualizar_so_se_o_pacote_estiver_pendente() {
        let home = PathBuf::from("/h");
        let ids = |s: &Sistema| -> Vec<&str> {
            acoes_base("git", &Status::Ok, s, &home)
                .iter()
                .map(|a| a.id)
                .collect()
        };
        assert_eq!(
            ids(&sistema(Gerenciador::Pacman, &["git"])),
            vec!["atualizar"]
        );
        assert!(ids(&sistema(Gerenciador::Pacman, &["vim"])).is_empty());
        let desconhecido = Sistema {
            gerenciador: Some(Gerenciador::Pacman),
            pendentes: None,
        };
        assert!(ids(&desconhecido).is_empty());
    }

    #[test]
    fn le_checkupdates() {
        let saida = "git 2.55.0-1 -> 2.56.0-1\ngithub-cli 2.80.0-1 -> 2.81.0-1\n";
        assert_eq!(
            ler_checkupdates(Some(0), saida),
            Some(["git".to_string(), "github-cli".to_string()].into())
        );
        assert_eq!(ler_checkupdates(Some(2), ""), Some(HashSet::new()));
        assert_eq!(ler_checkupdates(Some(1), "erro"), None);
        assert_eq!(ler_checkupdates(None, ""), None);
    }

    #[test]
    fn le_apt_upgradable() {
        let saida = "Listing... Done\n\
            git/noble-updates 1:2.43.0-1ubuntu7.3 amd64 [upgradable from: 1:2.43.0-1ubuntu7.2]\n\
            \n\
            gh/noble 2.45.0-1 amd64 [upgradable from: 2.44.0-1]\n";
        assert_eq!(
            ler_apt_upgradable(true, saida),
            Some(["git".to_string(), "gh".to_string()].into())
        );
        assert_eq!(
            ler_apt_upgradable(true, "Listing... Done\n"),
            Some(HashSet::new())
        );
        assert_eq!(ler_apt_upgradable(false, ""), None);
    }

    #[test]
    fn le_dnf_check_update() {
        let saida = "\ngit.x86_64 2.56.0-1.fc43 updates\n\
            dotnet-sdk-10.0.x86_64 10.0.1-1.fc43 updates\n";
        assert_eq!(
            ler_dnf_check_update(Some(100), saida),
            Some(["git".to_string(), "dotnet-sdk-10.0".to_string()].into())
        );
        assert_eq!(ler_dnf_check_update(Some(0), ""), Some(HashSet::new()));
        assert_eq!(ler_dnf_check_update(Some(1), "erro"), None);
    }

    #[test]
    fn dotnet_pelos_pacotes_do_requisito() {
        let mut r = requisito(false);
        r.pacotes = Some(Pacotes {
            pacman: Some("dotnet-sdk".into()),
            apt: Some("dotnet-sdk-10.0".into()),
            dnf: Some("dotnet-sdk-10.0".into()),
        });
        let pendentes = ["dotnet-sdk", "dotnet-sdk-10.0"];
        let caso = |r: &Requisito, g| terminal(&acoes_requisito(r, &sistema(g, &pendentes)));
        assert_eq!(
            caso(&r, Gerenciador::Pacman),
            "sudo pacman -S --needed dotnet-sdk"
        );
        assert_eq!(
            caso(&r, Gerenciador::Apt),
            "sudo apt-get install -y dotnet-sdk-10.0"
        );
        r.instalado = true;
        assert_eq!(
            caso(&r, Gerenciador::Dnf),
            "sudo dnf upgrade -y dotnet-sdk-10.0"
        );
        // Instalado e sem versão nova: nada a oferecer.
        assert!(acoes_requisito(&r, &sistema(Gerenciador::Dnf, &[])).is_empty());
        // Sem pacote para o gerenciador da máquina: instrução manual.
        r.instalado = false;
        r.pacotes = Some(Pacotes {
            pacman: None,
            apt: None,
            dnf: None,
        });
        let acoes = acoes_requisito(&r, &sistema(Gerenciador::Pacman, &[]));
        assert_eq!(acoes[0].execucao, Execucao::Manual("instale R".into()));
    }

    #[test]
    fn requisito_com_argv_roda_no_app() {
        let mut r = requisito(false);
        r.instalar = Some(vec!["x".into(), "i".into()]);
        r.atualizar = Some(vec!["x".into(), "u".into()]);
        let acoes = acoes_requisito(&r, &Sistema::default());
        assert_eq!((acoes[0].id, acoes[0].modo), ("instalar", Modo::App));
        r.instalado = true;
        assert_eq!(
            acoes_requisito(&r, &Sistema::default())[0].execucao,
            Execucao::App(vec!["x".into(), "u".into()])
        );
        // Instalado sem `atualizar` nem `pacotes`: nada a oferecer.
        r.atualizar = None;
        assert!(acoes_requisito(&r, &Sistema::default()).is_empty());
    }

    fn checagem(id: &str, status: Status) -> Checagem {
        let home = PathBuf::from("/h");
        Checagem {
            id: id.into(),
            nome: id.into(),
            acoes: acoes_base(id, &status, &sistema(Gerenciador::Pacman, &[]), &home),
            status,
            detalhe: String::new(),
            obrigatorio: true,
            grupo: crate::maquina::Grupo::Base,
        }
    }

    #[test]
    fn resolver_valida_item_acao_e_estado() {
        let checagens = vec![
            checagem("claude", Status::Ok),
            checagem("claude-conta", Status::Ok),
            checagem("repositorio", Status::Falta),
        ];
        assert_eq!(
            resolver(&checagens, "claude", "atualizar")
                .unwrap()
                .execucao,
            Execucao::App(argv(&["claude", "update"]))
        );
        let sair = resolver(&checagens, "claude-conta", "sair").unwrap();
        assert!(sair.confirmar);
        assert_eq!(
            resolver(&checagens, "repositorio", "clonar")
                .unwrap()
                .execucao,
            Execucao::Clonar
        );

        let erro = resolver(&checagens, "nao-existe", "instalar").unwrap_err();
        assert!(erro.contains("item desconhecido"), "{erro}");
        let erro = resolver(&checagens, "claude", "rm -rf").unwrap_err();
        assert!(erro.contains("ação desconhecida"), "{erro}");
        // Instalado: só atualizar; instalar é incompatível com o estado.
        let erro = resolver(&checagens, "claude", "instalar").unwrap_err();
        assert!(erro.contains("indisponível"), "{erro}");
        let erro = resolver(&checagens, "claude-conta", "entrar").unwrap_err();
        assert!(erro.contains("indisponível"), "{erro}");
    }

    #[test]
    fn instaladores_oficiais_iguais_ao_install_sh() {
        let home = PathBuf::from("/h");
        let claude = acoes_base("claude", &Status::Falta, &Sistema::default(), &home);
        assert_eq!(
            claude[0].execucao,
            Execucao::App(argv(&["bash", "-c", INSTALADOR_CLAUDE]))
        );
        for status in [Status::Ok, Status::Falta] {
            let rtk = acoes_base("rtk", &status, &Sistema::default(), &home);
            assert_eq!(
                rtk[0].execucao,
                Execucao::App(argv(&["bash", "-c", INSTALADOR_RTK]))
            );
        }
    }

    fn skill() -> SkillTerceiro {
        SkillTerceiro {
            nome: "a".into(),
            repositorio: "dono/a".into(),
            descricao: "faz a".into(),
        }
    }

    #[test]
    fn skill_instala_e_atualiza_com_npx() {
        let esperado = Execucao::App(argv(&[
            "npx",
            "-y",
            "skills",
            "add",
            "dono/a",
            "-g",
            "-a",
            "claude-code",
            "-s",
            "a",
            "-y",
        ]));
        let instalar = acoes_skill(&skill(), false, true);
        assert_eq!((instalar[0].id, instalar[0].modo), ("instalar", Modo::App));
        assert_eq!(instalar[0].execucao, esperado);
        let atualizar = acoes_skill(&skill(), true, true);
        assert_eq!(
            (atualizar[0].id, atualizar[0].rotulo),
            ("atualizar", "Verificar atualização")
        );
        assert_eq!(atualizar[0].execucao, esperado);
        let sem_npx = acoes_skill(&skill(), false, false);
        assert_eq!(
            sem_npx[0].execucao,
            Execucao::Manual("instale o Node.js (npx) e tente de novo".into())
        );
    }

    #[test]
    fn resolver_recusa_skill_fora_do_arquivo() {
        let claude_dir = std::env::temp_dir().join("dotfiles-teste-skill-resolver-vazio");
        let checagens = crate::maquina::itens_skills(&[skill()], &claude_dir, true);
        assert!(resolver(&checagens, "skill-a", "instalar").is_ok());
        let erro = resolver(&checagens, "skill-outra", "instalar").unwrap_err();
        assert!(erro.contains("item desconhecido"), "{erro}");
    }

    #[test]
    fn script_cita_so_o_necessario() {
        assert_eq!(
            script(&argv(&["gh", "auth", "logout", "-h", "github.com"])),
            "gh auth logout -h github.com"
        );
        assert_eq!(
            script(&argv(&["echo", "a b", "it's"])),
            r"echo 'a b' 'it'\''s'"
        );
    }
}
