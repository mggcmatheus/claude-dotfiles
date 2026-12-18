//! Checagem dos pré-requisitos da máquina. Só lê: nada aqui instala ou altera.
//! As ações oferecidas em cada item vêm de `acoes`, que é quem executa.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::acoes::{self, Acao, Sistema};
use crate::packs::Pack;
use crate::versoes::{self, Atualizacao};

#[derive(Debug, Serialize, PartialEq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Ok,
    Falta,
}

/// Seção da tela Máquina em que o item aparece.
#[derive(Debug, Serialize, PartialEq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Grupo {
    Base,
    Packs,
    Skills,
}

#[derive(Debug, Serialize)]
pub struct Checagem {
    pub id: String,
    pub nome: String,
    pub status: Status,
    pub detalhe: String,
    /// Obrigatório para a base; os opcionais só valem para algum pack.
    pub obrigatorio: bool,
    pub grupo: Grupo,
    pub acoes: Vec<Acao>,
}

/// Pastas onde instaladores de usuário põem binários. Aberto pelo menu do
/// sistema, o app não herda o PATH do shell (nvm, cargo, dotnet tools), então
/// essas pastas entram na busca mesmo fora do PATH.
pub(crate) fn pastas_extras(home: &Path) -> Vec<PathBuf> {
    vec![
        home.join(".local/bin"),
        home.join(".cargo/bin"),
        home.join(".dotnet/tools"),
    ]
}

/// Procura um executável pelo nome nas pastas dadas, na ordem.
pub fn localizar_em(comando: &str, pastas: &[PathBuf]) -> Option<PathBuf> {
    pastas
        .iter()
        .map(|pasta| pasta.join(comando))
        .find(|caminho| caminho.is_file())
}

pub(crate) fn localizar(comando: &str, home: &Path) -> Option<PathBuf> {
    let mut pastas: Vec<PathBuf> = env::var_os("PATH")
        .map(|path| env::split_paths(&path).collect())
        .unwrap_or_default();
    pastas.extend(pastas_extras(home));
    localizar_em(comando, &pastas)
}

/// Roda o comando e devolve a primeira linha da saída, ou o erro.
fn primeira_linha(executavel: &Path, args: &[&str]) -> Result<String, String> {
    let saida = Command::new(executavel)
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;
    let texto = if saida.stdout.is_empty() {
        saida.stderr
    } else {
        saida.stdout
    };
    let linha = String::from_utf8_lossy(&texto)
        .lines()
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    if saida.status.success() {
        Ok(linha)
    } else {
        Err(linha)
    }
}

/// Item da base com as ações da tabela de `acoes` para o estado dado.
fn item_base(
    id: &str,
    nome: &str,
    (status, detalhe): (Status, String),
    contexto: &Contexto,
) -> Checagem {
    let pacote = acoes::pacote_base(id, &contexto.sistema);
    let detalhe = com_pendencia(detalhe, status, pacote, &contexto.sistema);
    Checagem {
        acoes: acoes::acoes_base(id, &status, &contexto.sistema, &contexto.home),
        id: id.to_string(),
        nome: nome.to_string(),
        status,
        detalhe,
        obrigatorio: true,
        grupo: Grupo::Base,
    }
}

struct Contexto {
    home: PathBuf,
    sistema: Sistema,
}

/// Item de pacote instalado com versão nova no gerenciador avisa no detalhe.
fn com_pendencia(
    detalhe: String,
    status: Status,
    pacote: Option<&str>,
    sistema: &Sistema,
) -> String {
    match pacote {
        Some(p) if status == Status::Ok && sistema.pendente(p) => {
            format!("{detalhe} · atualização disponível")
        }
        _ => detalhe,
    }
}

/// Ajusta um item instalado conforme a consulta de versão: em dia não oferece
/// atualizar; com versão nova, avisa no detalhe e o botão vira "Atualizar".
/// Desconhecida mantém o "Verificar atualização" de sempre.
fn aplicar_atualizacao(mut item: Checagem, atualizacao: &Atualizacao) -> Checagem {
    match atualizacao {
        Atualizacao::Desconhecida => {}
        Atualizacao::EmDia => item.acoes.clear(),
        Atualizacao::Disponivel(nova) => {
            item.detalhe = format!("{} · atualização disponível ({nova})", item.detalhe);
            for acao in item.acoes.iter_mut().filter(|a| a.id == "atualizar") {
                acao.rotulo = "Atualizar";
            }
        }
    }
    item
}

fn versao(comando: &str, home: &Path) -> (Status, String) {
    match localizar(comando, home) {
        None => (Status::Falta, "não instalado".to_string()),
        Some(caminho) => match primeira_linha(&caminho, &["--version"]) {
            Ok(versao) => (Status::Ok, versao),
            Err(erro) => (Status::Falta, format!("instalado, mas falhou: {erro}")),
        },
    }
}

fn gh_logado(contexto: &Contexto) -> Checagem {
    let Some(gh) = localizar("gh", &contexto.home) else {
        // Sem o gh não há como entrar; a ação fica no item do gh.
        let mut c = item_base(
            "gh-login",
            "Login no GitHub",
            (Status::Falta, "gh não instalado".to_string()),
            contexto,
        );
        c.acoes.clear();
        return c;
    };
    // `gh auth status` sai com erro quando não há conta logada.
    let estado = match primeira_linha(&gh, &["auth", "status"]) {
        Ok(_) => (Status::Ok, "logado".to_string()),
        Err(_) => (Status::Falta, "rode gh auth login".to_string()),
    };
    item_base("gh-login", "Login no GitHub", estado, contexto)
}

/// Só instalado consulta a última versão; o Claude Code fica de fora (ver `versoes`).
fn rtk(contexto: &Contexto) -> Checagem {
    let (status, detalhe) = versao("rtk", &contexto.home);
    let atualizacao = if status == Status::Ok {
        versoes::atualizacao_rtk(&contexto.home, &detalhe)
    } else {
        Atualizacao::Desconhecida
    };
    let item = item_base("rtk", "RTK", (status, detalhe), contexto);
    aplicar_atualizacao(item, &atualizacao)
}

fn repositorio(contexto: &Contexto) -> Checagem {
    let caminho = contexto.home.join("dotfiles");
    let estado = if caminho.join(".git").exists() {
        (Status::Ok, caminho.display().to_string())
    } else {
        (
            Status::Falta,
            format!("{} ainda não clonado", caminho.display()),
        )
    };
    item_base("repositorio", "Repositório dotfiles", estado, contexto)
}

/// Lê a saída JSON de `claude auth status`: logado mostra o e-mail (ou o
/// método de autenticação, se não houver e-mail).
pub fn ler_auth_status(texto: &str) -> Result<(Status, String), String> {
    let valor: Value =
        serde_json::from_str(texto).map_err(|e| format!("saída de claude auth status: {e}"))?;
    let logado = valor
        .get("loggedIn")
        .and_then(Value::as_bool)
        .ok_or("claude auth status sem loggedIn")?;
    if !logado {
        return Ok((Status::Falta, "não logado".to_string()));
    }
    let texto = |chave| valor.get(chave).and_then(Value::as_str);
    let detalhe = texto("email")
        .or_else(|| texto("authMethod"))
        .unwrap_or("logado");
    Ok((Status::Ok, detalhe.to_string()))
}

fn claude_conta(contexto: &Contexto) -> Checagem {
    let Some(claude) = localizar("claude", &contexto.home) else {
        let mut c = item_base(
            "claude-conta",
            "Conta do Claude",
            (Status::Falta, "instale o Claude Code".to_string()),
            contexto,
        );
        c.acoes.clear();
        return c;
    };
    // Deslogado, o comando pode sair com erro; o JSON no stdout vale igual.
    let estado = Command::new(claude)
        .args(["auth", "status", "--json"])
        .output()
        .map_err(|e| e.to_string())
        .and_then(|saida| ler_auth_status(&String::from_utf8_lossy(&saida.stdout)));
    match estado {
        Ok(estado) => item_base("claude-conta", "Conta do Claude", estado, contexto),
        Err(erro) => {
            let mut c = item_base(
                "claude-conta",
                "Conta do Claude",
                (Status::Falta, erro),
                contexto,
            );
            c.acoes.clear();
            c
        }
    }
}

/// Um item por pré-requisito dos packs internos (externos não têm requisitos).
pub fn itens_packs(
    packs: &[Pack],
    sistema: &Sistema,
    achar: impl Fn(&str) -> Option<PathBuf>,
) -> Vec<Checagem> {
    packs
        .iter()
        .flat_map(|pack| {
            pack.requisitos.iter().map(|r| {
                let (status, detalhe) = match achar(&r.comando) {
                    Some(caminho) if r.instalado => (Status::Ok, caminho.display().to_string()),
                    _ => (Status::Falta, format!("não instalado: {}", r.ajuda)),
                };
                Checagem {
                    id: format!("pack-{}-{}", pack.nome, r.id),
                    nome: format!("{} (pack {})", r.nome, pack.nome),
                    detalhe: com_pendencia(
                        detalhe,
                        status,
                        acoes::pacote_requisito(r, sistema),
                        sistema,
                    ),
                    status,
                    obrigatorio: false,
                    grupo: Grupo::Packs,
                    acoes: acoes::acoes_requisito(r, sistema),
                }
            })
        })
        .collect()
}

/// Requisito instalado que declara `versao_nuget` consulta a última versão.
/// O mesmo pacote pedido por dois packs é consultado uma vez (a segunda vem do
/// cache do disco).
fn aplicar_versoes_nuget(itens: Vec<Checagem>, packs: &[Pack], home: &Path) -> Vec<Checagem> {
    itens
        .into_iter()
        .map(|item| {
            let requisito = packs.iter().find_map(|p| {
                p.requisitos
                    .iter()
                    .find(|r| item.id == format!("pack-{}-{}", p.nome, r.id))
            });
            match requisito {
                Some(r) if r.instalado && item.status == Status::Ok => {
                    match r.versao_nuget.as_deref() {
                        Some(pacote) => aplicar_atualizacao(
                            item,
                            &versoes::atualizacao_dotnet_tool(home, pacote),
                        ),
                        None => item,
                    }
                }
                _ => item,
            }
        })
        .collect()
}

fn checar_packs(contexto: &Contexto) -> Vec<Checagem> {
    let dotfiles = contexto.home.join("dotfiles");
    // Sem o repositório ainda não há packs; o item "repositorio" já avisa.
    if !dotfiles.is_dir() {
        return vec![];
    }
    // A Máquina vale para a máquina toda: usa o perfil padrão.
    match crate::perfis::resolver(&contexto.home, "claude")
        .and_then(|perfil| crate::packs::listar_packs(&dotfiles, &contexto.home, &perfil))
    {
        Ok(packs) => {
            let itens = itens_packs(&packs, &contexto.sistema, |c| localizar(c, &contexto.home));
            aplicar_versoes_nuget(itens, &packs, &contexto.home)
        }
        Err(erro) => vec![Checagem {
            id: "packs".to_string(),
            nome: "Packs".to_string(),
            status: Status::Falta,
            detalhe: erro,
            obrigatorio: false,
            grupo: Grupo::Packs,
            acoes: vec![],
        }],
    }
}

#[derive(Debug, Deserialize, Clone, PartialEq)]
pub struct SkillTerceiro {
    pub nome: String,
    pub repositorio: String,
    pub descricao: String,
}

#[derive(Deserialize)]
struct ArquivoSkills {
    skills: Vec<SkillTerceiro>,
}

/// Lê `claude/skills-terceiros.json`; arquivo ausente vale como lista vazia.
pub fn ler_skills_terceiros(caminho: &Path) -> Result<Vec<SkillTerceiro>, String> {
    let texto = match std::fs::read_to_string(caminho) {
        Ok(texto) => texto,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(format!("{}: {e}", caminho.display())),
    };
    let arquivo: ArquivoSkills =
        serde_json::from_str(&texto).map_err(|e| format!("{}: {e}", caminho.display()))?;
    // O nome vira pasta em ~/.claude/skills; kebab-case impede sair dela.
    if let Some(skill) = arquivo.skills.iter().find(|s| !kebab(&s.nome)) {
        return Err(format!(
            "{}: nome de skill inválido \"{}\" (use kebab-case)",
            caminho.display(),
            skill.nome
        ));
    }
    Ok(arquivo.skills)
}

fn kebab(nome: &str) -> bool {
    !nome.is_empty()
        && nome.split('-').all(|parte| {
            !parte.is_empty()
                && parte
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}

/// Um item por skill de terceiros; instalada = pasta em `<claude_dir>/skills`.
pub fn itens_skills(skills: &[SkillTerceiro], claude_dir: &Path, tem_npx: bool) -> Vec<Checagem> {
    skills
        .iter()
        .map(|skill| {
            let instalada = claude_dir.join("skills").join(&skill.nome).is_dir();
            let (status, detalhe) = if instalada {
                (Status::Ok, skill.descricao.clone())
            } else {
                (Status::Falta, "não instalada".to_string())
            };
            Checagem {
                id: format!("skill-{}", skill.nome),
                nome: format!("Skill {}", skill.nome),
                status,
                detalhe,
                obrigatorio: false,
                grupo: Grupo::Skills,
                acoes: acoes::acoes_skill(skill, instalada, tem_npx),
            }
        })
        .collect()
}

fn checar_skills(contexto: &Contexto) -> Vec<Checagem> {
    let arquivo = contexto.home.join("dotfiles/claude/skills-terceiros.json");
    match ler_skills_terceiros(&arquivo) {
        Ok(skills) => itens_skills(
            &skills,
            &crate::base::claude_dir(&contexto.home),
            localizar("npx", &contexto.home).is_some(),
        ),
        Err(erro) => vec![Checagem {
            id: "skills".to_string(),
            nome: "Skills de terceiros".to_string(),
            status: Status::Falta,
            detalhe: erro,
            obrigatorio: false,
            grupo: Grupo::Skills,
            acoes: vec![],
        }],
    }
}

pub fn checar(home: &Path) -> Vec<Checagem> {
    let contexto = Contexto {
        home: home.to_path_buf(),
        sistema: acoes::sistema_da_maquina(home),
    };
    let mut itens = vec![
        item_base("git", "Git", versao("git", home), &contexto),
        item_base("gh", "GitHub CLI", versao("gh", home), &contexto),
        gh_logado(&contexto),
        repositorio(&contexto),
        item_base("claude", "Claude Code", versao("claude", home), &contexto),
        claude_conta(&contexto),
        rtk(&contexto),
    ];
    itens.extend(checar_packs(&contexto));
    itens.extend(checar_skills(&contexto));
    itens
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;

    fn pasta_temporaria(nome: &str) -> PathBuf {
        let pasta = env::temp_dir().join(format!("dotfiles-teste-{nome}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&pasta);
        fs::create_dir_all(&pasta).unwrap();
        pasta
    }

    #[test]
    fn localiza_na_primeira_pasta_que_tem_o_comando() {
        let a = pasta_temporaria("a");
        let b = pasta_temporaria("b");
        fs::write(b.join("ferramenta"), "").unwrap();

        assert_eq!(
            localizar_em("ferramenta", &[a.clone(), b.clone()]),
            Some(b.join("ferramenta"))
        );
        assert_eq!(localizar_em("inexistente", &[a, b]), None);
    }

    #[test]
    fn atualizacao_decide_as_acoes_do_item_instalado() {
        let contexto = Contexto {
            home: pasta_temporaria("atualizacao"),
            sistema: Sistema::default(),
        };
        let base = || {
            item_base(
                "rtk",
                "RTK",
                (Status::Ok, "rtk 1.2.0".to_string()),
                &contexto,
            )
        };
        let rotulos = |c: &Checagem| c.acoes.iter().map(|a| a.rotulo).collect::<Vec<_>>();

        // Sem como saber: o botão de sempre.
        let c = aplicar_atualizacao(base(), &Atualizacao::Desconhecida);
        assert_eq!(rotulos(&c), vec!["Verificar atualização"]);
        assert_eq!(c.detalhe, "rtk 1.2.0");

        // Em dia: nada para atualizar.
        let c = aplicar_atualizacao(base(), &Atualizacao::EmDia);
        assert!(c.acoes.is_empty());

        // Versão nova: avisa e o botão passa a "Atualizar".
        let c = aplicar_atualizacao(base(), &Atualizacao::Disponivel("1.3.0".to_string()));
        assert_eq!(rotulos(&c), vec!["Atualizar"]);
        assert_eq!(c.detalhe, "rtk 1.2.0 · atualização disponível (1.3.0)");
        assert_eq!(c.acoes[0].id, "atualizar");
    }

    #[test]
    fn versao_nuget_so_consulta_requisito_instalado_que_declara() {
        let home = pasta_temporaria("nuget");
        let requisito = |id: &str, nuget: Option<&str>, instalado: bool| crate::packs::Requisito {
            id: id.into(),
            nome: id.into(),
            comando: id.into(),
            instalar: None,
            atualizar: Some(vec!["dotnet".into(), "tool".into(), "update".into()]),
            pacotes: None,
            ajuda: "a".into(),
            versao_nuget: nuget.map(str::to_string),
            instalado,
        };
        let pack = Pack {
            nome: "p".into(),
            descricao: String::new(),
            requisitos: vec![
                requisito("sem-fonte", None, true),
                requisito("ausente", Some("pacote-que-nao-existe"), false),
            ],
            externo: false,
            id_plugin: "p@dotfiles".into(),
            marketplace_url: None,
            ativo_global: false,
        };
        let itens = itens_packs(std::slice::from_ref(&pack), &Sistema::default(), |c| {
            Some(PathBuf::from(format!("/usr/bin/{c}")))
        });
        let resumo = |itens: &[Checagem]| -> Vec<(String, String)> {
            itens
                .iter()
                .map(|i| (i.id.clone(), i.detalhe.clone()))
                .collect()
        };
        let antes = resumo(&itens);

        // Sem `versao_nuget`, ou não instalado, nada é consultado nem alterado.
        let depois = aplicar_versoes_nuget(itens, &[pack], &home);
        assert_eq!(antes, resumo(&depois));
    }

    #[test]
    fn repositorio_ausente_falta_e_oferece_clonar() {
        let home = pasta_temporaria("home-vazio");
        let contexto = Contexto {
            home,
            sistema: Sistema::default(),
        };
        let checagem = repositorio(&contexto);
        assert_eq!(checagem.status, Status::Falta);
        let ids: Vec<&str> = checagem.acoes.iter().map(|a| a.id).collect();
        assert_eq!(ids, vec!["clonar"]);
    }

    #[test]
    fn comando_inexistente_falta() {
        let home = pasta_temporaria("home-sem-nada");
        let (status, detalhe) = versao("comando-que-nao-existe-123", &home);
        assert_eq!(status, Status::Falta);
        assert_eq!(detalhe, "não instalado");
    }

    #[test]
    fn le_claude_auth_status() {
        let logado = r#"{"loggedIn":true,"authMethod":"claude.ai","email":"pessoa@exemplo.com"}"#;
        assert_eq!(
            ler_auth_status(logado).unwrap(),
            (Status::Ok, "pessoa@exemplo.com".to_string())
        );
        let sem_email = r#"{"loggedIn":true,"authMethod":"apiKey"}"#;
        assert_eq!(
            ler_auth_status(sem_email).unwrap(),
            (Status::Ok, "apiKey".to_string())
        );
        let deslogado = r#"{"loggedIn":false,"authMethod":"none"}"#;
        assert_eq!(ler_auth_status(deslogado).unwrap().0, Status::Falta);
        assert!(ler_auth_status("não é json").is_err());
    }

    #[test]
    fn monta_itens_de_pack_do_marketplace() {
        let dotfiles = pasta_temporaria("marketplace");
        let escrever = |relativo: &str, texto: &str| {
            let caminho = dotfiles.join(relativo);
            fs::create_dir_all(caminho.parent().unwrap()).unwrap();
            fs::write(caminho, texto).unwrap();
        };
        escrever(
            ".claude-plugin/marketplace.json",
            r#"{"name":"dotfiles","plugins":[{"name":"jogo","source":"./packs/jogo"}]}"#,
        );
        escrever(
            "packs/jogo/requisitos.json",
            r#"{"requisitos":[
                {"id":"sdk","nome":"SDK","comando":"sdk-falso","instalar":null,
                 "pacotes":{"pacman":"sdk-pkg"},"ajuda":"instale o SDK"},
                {"id":"lsp","nome":"LSP","comando":"lsp-falso","instalar":["sdk-falso","i"],
                 "atualizar":["sdk-falso","u"],"ajuda":"x"}
            ]}"#,
        );
        let bin = pasta_temporaria("marketplace-bin");
        fs::write(bin.join("sdk-falso"), "").unwrap();
        let pastas = vec![bin.clone()];
        let achar = |c: &str| localizar_em(c, &pastas);
        let vazio = dotfiles.join("nao-existe");
        let packs = crate::packs::listar_packs_com(&dotfiles, &vazio, &vazio, achar).unwrap();

        let sistema = Sistema {
            gerenciador: Some(acoes::Gerenciador::Pacman),
            pendentes: Some(["sdk-pkg".to_string()].into()),
        };
        let itens = itens_packs(&packs, &sistema, achar);
        let resumo: Vec<(&str, &str, Status, Vec<&str>)> = itens
            .iter()
            .map(|c| {
                (
                    c.id.as_str(),
                    c.nome.as_str(),
                    c.status,
                    c.acoes.iter().map(|a| a.id).collect(),
                )
            })
            .collect();
        assert_eq!(
            resumo,
            vec![
                (
                    "pack-jogo-sdk",
                    "SDK (pack jogo)",
                    Status::Ok,
                    vec!["atualizar"]
                ),
                (
                    "pack-jogo-lsp",
                    "LSP (pack jogo)",
                    Status::Falta,
                    vec!["instalar"]
                ),
            ]
        );
        assert!(itens.iter().all(|c| !c.obrigatorio));
        assert_eq!(
            itens[0].detalhe,
            format!(
                "{} · atualização disponível",
                bin.join("sdk-falso").display()
            )
        );
    }

    #[test]
    fn le_arquivo_de_skills_de_terceiros() {
        let pasta = pasta_temporaria("skills-arquivo");
        let arquivo = pasta.join("skills-terceiros.json");
        assert_eq!(ler_skills_terceiros(&arquivo).unwrap(), vec![]);

        fs::write(
            &arquivo,
            r#"{"skills":[{"nome":"a","repositorio":"dono/a","descricao":"faz a"}]}"#,
        )
        .unwrap();
        assert_eq!(
            ler_skills_terceiros(&arquivo).unwrap(),
            vec![SkillTerceiro {
                nome: "a".into(),
                repositorio: "dono/a".into(),
                descricao: "faz a".into(),
            }]
        );

        fs::write(&arquivo, "não é json").unwrap();
        assert!(ler_skills_terceiros(&arquivo).is_err());

        // Nome que sairia de ~/.claude/skills é recusado.
        fs::write(
            &arquivo,
            r#"{"skills":[{"nome":"../fora","repositorio":"a/b","descricao":"x"}]}"#,
        )
        .unwrap();
        let erro = ler_skills_terceiros(&arquivo).unwrap_err();
        assert!(erro.contains("kebab-case"), "{erro}");
    }

    #[test]
    fn itens_de_skill_conforme_a_pasta() {
        let claude_dir = pasta_temporaria("skills-claude");
        fs::create_dir_all(claude_dir.join("skills/a")).unwrap();
        let skill = |nome: &str| SkillTerceiro {
            nome: nome.into(),
            repositorio: format!("dono/{nome}"),
            descricao: format!("faz {nome}"),
        };
        let itens = itens_skills(&[skill("a"), skill("b")], &claude_dir, true);
        let resumo: Vec<(&str, &str, Status, &str, Vec<&str>)> = itens
            .iter()
            .map(|c| {
                (
                    c.id.as_str(),
                    c.nome.as_str(),
                    c.status,
                    c.detalhe.as_str(),
                    c.acoes.iter().map(|a| a.id).collect(),
                )
            })
            .collect();
        assert_eq!(
            resumo,
            vec![
                ("skill-a", "Skill a", Status::Ok, "faz a", vec!["atualizar"]),
                (
                    "skill-b",
                    "Skill b",
                    Status::Falta,
                    "não instalada",
                    vec!["instalar"]
                ),
            ]
        );
        assert!(itens
            .iter()
            .all(|c| !c.obrigatorio && c.grupo == Grupo::Skills));
    }

    /// Diagnóstico manual da máquina real, só leitura:
    /// `cargo test -- --ignored --nocapture`. Não executa nenhuma ação.
    #[test]
    #[ignore]
    fn imprime_checagem_da_maquina_real() {
        let home = PathBuf::from(env::var_os("HOME").unwrap());
        for c in checar(&home) {
            let acoes: Vec<&str> = c.acoes.iter().map(|a| a.id).collect();
            // O detalhe da conta traz o e-mail; fica fora da saída.
            let detalhe = if c.id == "claude-conta" {
                "(oculto)"
            } else {
                &c.detalhe
            };
            println!("{:?} {:<34} {} {:?}", c.status, c.nome, detalhe, acoes);
        }
        let sistema = acoes::sistema_da_maquina(&home);
        println!(
            "gerenciador {:?}, pendentes: {:?}",
            sistema.gerenciador,
            sistema.pendentes.map(|p| p.len())
        );
    }
}
