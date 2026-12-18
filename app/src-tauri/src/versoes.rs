//! Consulta da última versão publicada de uma ferramenta da base, para a tela
//! Máquina só oferecer "Atualizar" quando há versão nova.
//!
//! Qualquer falha (sem rede, resposta inesperada, timeout) vira
//! `Atualizacao::Desconhecida`, e a tela mantém o botão "Verificar
//! atualização" de sempre: a checagem nunca esconde uma ação por engano.
//!
//! Fontes: releases do GitHub (RTK) e NuGet (ferramentas `dotnet tool`, como
//! o Roslyn). O Claude Code não entra: o instalador nativo publica antes do
//! npm, então o npm diria "em dia" para uma versão que já ficou para trás e o
//! botão sumiria.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const URL_RTK: &str = "https://api.github.com/repos/rtk-ai/rtk/releases/latest";
const TTL_SUCESSO: u64 = 24 * 3600;
// Falha curta: offline, a tela abre sem esperar 3 s a cada visita.
const TTL_FALHA: u64 = 3600;

#[derive(Debug, Clone, PartialEq)]
pub enum Atualizacao {
    /// Sem como saber: mantém o botão de sempre.
    Desconhecida,
    EmDia,
    Disponivel(String),
}

/// Versão no formato semver: núcleo numérico (`N.N` ou `N.N.N`) e, depois de
/// `-`, identificadores de pré-lançamento (`5.13.0-1.26514.10`).
#[derive(Debug, PartialEq)]
struct Semver {
    nucleo: Vec<u64>,
    pre: Vec<String>,
}

fn semver(texto: &str) -> Option<Semver> {
    let texto = texto.trim().trim_start_matches('v');
    let (nucleo, pre) = match texto.split_once('-') {
        Some((n, p)) => (n, Some(p)),
        None => (texto, None),
    };
    let nucleo: Option<Vec<u64>> = nucleo.split('.').map(|p| p.parse().ok()).collect();
    let nucleo = nucleo.filter(|n| n.len() >= 2)?;
    let pre: Vec<String> = pre
        .map(|p| p.split('.').map(str::to_string).collect())
        .unwrap_or_default();
    let valido =
        |i: &String| !i.is_empty() && i.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    pre.iter().all(valido).then_some(Semver { nucleo, pre })
}

fn so_digitos(identificador: &str) -> bool {
    identificador.chars().all(|c| c.is_ascii_digit())
}

/// Ordem do semver: o núcleo manda; com núcleo igual, a versão final é maior
/// que a de pré-lançamento, e os identificadores comparam um a um (número
/// contra número, número antes de texto, texto em ordem alfabética).
fn ordem(a: &Semver, b: &Semver) -> Ordering {
    let tamanho = a.nucleo.len().max(b.nucleo.len());
    let preenche = |v: &[u64]| {
        let mut v = v.to_vec();
        v.resize(tamanho, 0);
        v
    };
    let por_nucleo = preenche(&a.nucleo).cmp(&preenche(&b.nucleo));
    if por_nucleo != Ordering::Equal {
        return por_nucleo;
    }
    match (a.pre.is_empty(), b.pre.is_empty()) {
        (true, true) => return Ordering::Equal,
        (true, false) => return Ordering::Greater,
        (false, true) => return Ordering::Less,
        _ => {}
    }
    for (x, y) in a.pre.iter().zip(&b.pre) {
        let ordem = match (so_digitos(x), so_digitos(y)) {
            // Sem zero à esquerda, mais dígitos é número maior (não estoura u64).
            (true, true) => x.len().cmp(&y.len()).then_with(|| x.cmp(y)),
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => x.cmp(y),
        };
        if ordem != Ordering::Equal {
            return ordem;
        }
    }
    a.pre.len().cmp(&b.pre.len())
}

/// Primeira versão no texto (`rtk 1.2.0`, `2.1.340 (Claude Code)`,
/// `5.13.0-1.26514.10`), sem o prefixo `v`.
pub fn extrair_versao(texto: &str) -> Option<String> {
    texto
        .split_whitespace()
        .map(|t| {
            t.trim_matches(|c: char| !c.is_ascii_alphanumeric())
                .trim_start_matches('v')
        })
        .find(|t| semver(t).is_some())
        .map(str::to_string)
}

/// `nova` é estritamente maior que `atual`; versão ilegível nunca é "mais nova".
pub fn e_mais_nova(nova: &str, atual: &str) -> bool {
    match (semver(nova), semver(atual)) {
        (Some(a), Some(b)) => ordem(&a, &b) == Ordering::Greater,
        _ => false,
    }
}

/// `tag_name` da resposta de `releases/latest` do GitHub, sem o prefixo `v`;
/// pré-lançamento não conta.
pub fn ler_tag_github(json: &str) -> Option<String> {
    let valor: Value = serde_json::from_str(json).ok()?;
    if valor.get("prerelease").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    let tag = valor.get("tag_name")?.as_str()?.trim_start_matches('v');
    semver(tag).map(|_| tag.to_string())
}

/// Maior versão da lista `versions` do índice do NuGet (flat container). Só
/// considera pré-lançamento quando `com_pre`: quem instalou uma pré-versão
/// (`--prerelease`) acompanha as pré-versões.
pub fn ler_ultima_nuget(json: &str, com_pre: bool) -> Option<String> {
    let valor: Value = serde_json::from_str(json).ok()?;
    valor
        .get("versions")?
        .as_array()?
        .iter()
        .filter_map(Value::as_str)
        .filter_map(|v| semver(v).map(|s| (v, s)))
        .filter(|(_, s)| com_pre || s.pre.is_empty())
        .max_by(|(_, a), (_, b)| ordem(a, b))
        .map(|(v, _)| v.to_string())
}

/// Versão instalada de uma ferramenta na saída de `dotnet tool list -g`
/// (colunas: ID do pacote, versão, comandos).
pub fn ler_versao_dotnet_tool(saida: &str, pacote: &str) -> Option<String> {
    saida.lines().find_map(|linha| {
        let mut colunas = linha.split_whitespace();
        let id = colunas.next()?;
        let versao = colunas.next()?;
        (id.eq_ignore_ascii_case(pacote) && semver(versao).is_some()).then(|| versao.to_string())
    })
}

/// O pacote entra na URL: só os caracteres que um id do NuGet usa.
fn pacote_valido(pacote: &str) -> bool {
    !pacote.is_empty()
        && pacote
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

#[derive(Debug, Serialize, Deserialize, Default)]
struct Cache(BTreeMap<String, Entrada>);

#[derive(Debug, Serialize, Deserialize)]
struct Entrada {
    consultado_em: u64,
    versao: Option<String>,
}

fn arquivo_cache(home: &Path) -> PathBuf {
    home.join(".cache/dotfiles/versoes.json")
}

fn agora() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Última versão conhecida de `id`: do cache se ainda vale, senão de `buscar`.
fn ultima_versao_com(
    arquivo: &Path,
    agora: u64,
    id: &str,
    buscar: impl FnOnce() -> Option<String>,
) -> Option<String> {
    let mut cache: Cache = fs::read_to_string(arquivo)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    if let Some(e) = cache.0.get(id) {
        let ttl = if e.versao.is_some() {
            TTL_SUCESSO
        } else {
            TTL_FALHA
        };
        if agora.saturating_sub(e.consultado_em) < ttl {
            return e.versao.clone();
        }
    }
    let versao = buscar();
    cache.0.insert(
        id.to_string(),
        Entrada {
            consultado_em: agora,
            versao: versao.clone(),
        },
    );
    // Cache é otimização: se não gravar, só consulta de novo na próxima vez.
    if let Some(pasta) = arquivo.parent() {
        let _ = fs::create_dir_all(pasta);
    }
    if let Ok(texto) = serde_json::to_string(&cache) {
        let _ = fs::write(arquivo, texto);
    }
    versao
}

fn buscar_github(url: &str) -> Option<String> {
    let saida = Command::new("curl")
        .args([
            "-fsS",
            "--max-time",
            "3",
            "-H",
            "Accept: application/vnd.github+json",
            url,
        ])
        .output()
        .ok()?;
    if !saida.status.success() {
        return None;
    }
    ler_tag_github(&String::from_utf8_lossy(&saida.stdout))
}

fn buscar_nuget(pacote: &str, com_pre: bool) -> Option<String> {
    if !pacote_valido(pacote) {
        return None;
    }
    // O flat container do NuGet exige o id em minúsculas.
    let url = format!(
        "https://api.nuget.org/v3-flatcontainer/{}/index.json",
        pacote.to_ascii_lowercase()
    );
    let saida = Command::new("curl")
        .args(["-fsS", "--max-time", "3", &url])
        .output()
        .ok()?;
    if !saida.status.success() {
        return None;
    }
    ler_ultima_nuget(&String::from_utf8_lossy(&saida.stdout), com_pre)
}

fn comparar(instalada: &str, ultima: Option<String>) -> Atualizacao {
    match (extrair_versao(instalada), ultima) {
        (Some(atual), Some(nova)) if e_mais_nova(&nova, &atual) => Atualizacao::Disponivel(nova),
        (Some(_), Some(_)) => Atualizacao::EmDia,
        _ => Atualizacao::Desconhecida,
    }
}

/// `detalhe` é a saída de `rtk --version`.
pub fn atualizacao_rtk(home: &Path, detalhe: &str) -> Atualizacao {
    let ultima = ultima_versao_com(&arquivo_cache(home), agora(), "rtk", || {
        buscar_github(URL_RTK)
    });
    comparar(detalhe, ultima)
}

/// Ferramenta global do `dotnet tool` (ex.: `roslyn-language-server`): lê a
/// versão instalada de `dotnet tool list -g` e compara com o NuGet.
pub fn atualizacao_dotnet_tool(home: &Path, pacote: &str) -> Atualizacao {
    let Some(dotnet) = crate::maquina::localizar("dotnet", home) else {
        return Atualizacao::Desconhecida;
    };
    let Ok(saida) = Command::new(dotnet).args(["tool", "list", "-g"]).output() else {
        return Atualizacao::Desconhecida;
    };
    let Some(instalada) = ler_versao_dotnet_tool(&String::from_utf8_lossy(&saida.stdout), pacote)
    else {
        return Atualizacao::Desconhecida;
    };
    let com_pre = semver(&instalada).is_some_and(|s| !s.pre.is_empty());
    let modo = if com_pre { "pre" } else { "estavel" };
    let ultima = ultima_versao_com(
        &arquivo_cache(home),
        agora(),
        &format!("nuget:{pacote}:{modo}"),
        || buscar_nuget(pacote, com_pre),
    );
    comparar(&instalada, ultima)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pasta_temporaria(nome: &str) -> PathBuf {
        let pasta =
            std::env::temp_dir().join(format!("dotfiles-versoes-{nome}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&pasta);
        fs::create_dir_all(&pasta).unwrap();
        pasta
    }

    #[test]
    fn extrai_a_versao_do_texto_do_comando() {
        assert_eq!(extrair_versao("rtk 1.2.0"), Some("1.2.0".into()));
        assert_eq!(
            extrair_versao("2.1.340 (Claude Code)"),
            Some("2.1.340".into())
        );
        assert_eq!(extrair_versao("v0.45."), Some("0.45".into()));
        assert_eq!(extrair_versao("sem versão"), None);
        assert_eq!(extrair_versao("7"), None);
    }

    #[test]
    fn compara_versoes_numericamente() {
        assert!(e_mais_nova("1.10.0", "1.9.9"));
        assert!(e_mais_nova("1.3", "1.2.9"));
        assert!(!e_mais_nova("1.2.0", "1.2"));
        assert!(!e_mais_nova("1.2.0", "1.2.0"));
        assert!(!e_mais_nova("1.1.0", "1.2.0"));
        assert!(!e_mais_nova("abc", "1.2.0"));
    }

    // Resposta gravada de releases/latest (campos reduzidos).
    #[test]
    fn le_a_tag_da_resposta_do_github() {
        let json = r#"{"url":"x","tag_name":"v1.3.0","name":"v1.3.0","prerelease":false}"#;
        assert_eq!(ler_tag_github(json), Some("1.3.0".into()));
        assert_eq!(
            ler_tag_github(r#"{"tag_name":"v2.0.0","prerelease":true}"#),
            None
        );
        assert_eq!(ler_tag_github(r#"{"tag_name":"nightly"}"#), None);
        assert_eq!(ler_tag_github(r#"{"message":"rate limit exceeded"}"#), None);
        assert_eq!(ler_tag_github("não é json"), None);
    }

    #[test]
    fn decide_a_atualizacao() {
        assert_eq!(
            comparar("rtk 1.2.0", Some("1.3.0".into())),
            Atualizacao::Disponivel("1.3.0".into())
        );
        assert_eq!(
            comparar("rtk 1.3.0", Some("1.3.0".into())),
            Atualizacao::EmDia
        );
        // Instalada à frente da publicada (build local): não oferece "atualizar".
        assert_eq!(
            comparar("rtk 1.4.0", Some("1.3.0".into())),
            Atualizacao::EmDia
        );
        assert_eq!(comparar("rtk 1.2.0", None), Atualizacao::Desconhecida);
        assert_eq!(
            comparar("sem versão", Some("1.3.0".into())),
            Atualizacao::Desconhecida
        );
    }

    #[test]
    fn cache_vale_por_24h_e_falha_por_1h() {
        let pasta = pasta_temporaria("cache");
        let arquivo = pasta.join("sub/versoes.json");
        let mut chamadas = 0;

        let v = ultima_versao_com(&arquivo, 1000, "rtk", || {
            chamadas += 1;
            Some("1.3.0".into())
        });
        assert_eq!(v, Some("1.3.0".into()));

        // Dentro de 24h não busca de novo, mesmo que a fonte já diga outra coisa.
        let v = ultima_versao_com(&arquivo, 1000 + TTL_SUCESSO - 1, "rtk", || {
            chamadas += 1;
            Some("9.9.9".into())
        });
        assert_eq!(v, Some("1.3.0".into()));
        assert_eq!(chamadas, 1);

        // Passou o TTL: busca; a falha é guardada e vale só por 1h.
        let v = ultima_versao_com(&arquivo, 1000 + TTL_SUCESSO, "rtk", || {
            chamadas += 1;
            None
        });
        assert_eq!(v, None);
        let v = ultima_versao_com(&arquivo, 1000 + TTL_SUCESSO + TTL_FALHA - 1, "rtk", || {
            chamadas += 1;
            Some("1.4.0".into())
        });
        assert_eq!(v, None);
        assert_eq!(chamadas, 2);
        let v = ultima_versao_com(&arquivo, 1000 + TTL_SUCESSO + TTL_FALHA, "rtk", || {
            chamadas += 1;
            Some("1.4.0".into())
        });
        assert_eq!(v, Some("1.4.0".into()));
    }

    #[test]
    fn semver_ordena_pre_lancamento() {
        // Mesmo núcleo, build de pré-lançamento mais novo.
        assert!(e_mais_nova("5.13.0-1.26514.10", "5.13.0-1.26507.4"));
        assert!(!e_mais_nova("5.13.0-1.26507.4", "5.13.0-1.26514.10"));
        // Número compara como número, não como texto (26514 > 9999).
        assert!(e_mais_nova("5.13.0-1.26514.10", "5.13.0-1.9999.10"));
        assert!(e_mais_nova("5.13.0-1.26514.10", "5.13.0-1.26514.9"));
        // A versão final é maior que qualquer pré-lançamento do mesmo núcleo.
        assert!(e_mais_nova("5.13.0", "5.13.0-1.26514.10"));
        assert!(!e_mais_nova("5.13.0-1.26514.10", "5.13.0"));
        // O núcleo manda sobre o pré-lançamento.
        assert!(e_mais_nova("5.14.0-1.1.1", "5.13.0"));
        // Número antes de texto; mais identificadores é maior com prefixo igual.
        assert!(e_mais_nova("1.0.0-rc", "1.0.0-1"));
        assert!(e_mais_nova("1.0.0-rc.1", "1.0.0-rc"));
        assert!(!e_mais_nova("5.13.0-1.26514.10", "5.13.0-1.26514.10"));
        assert_eq!(
            extrair_versao("roslyn 5.13.0-1.26514.10 (x)"),
            Some("5.13.0-1.26514.10".into())
        );
    }

    #[test]
    fn le_a_ultima_versao_do_indice_do_nuget() {
        // Índice gravado (versões em ordem crescente, todas de pré-lançamento).
        let json = r#"{"versions":["5.12.0-1.26426.8","5.12.0-1.26475.2","5.13.0-1.26507.4","5.13.0-1.26514.10"]}"#;
        assert_eq!(
            ler_ultima_nuget(json, true),
            Some("5.13.0-1.26514.10".into())
        );
        // Quem usa versão final não vê pré-lançamento; sem final, nada.
        assert_eq!(ler_ultima_nuget(json, false), None);
        let misto = r#"{"versions":["1.0.0","2.0.0-rc.1","1.5.0","2.0.0-rc.2"]}"#;
        assert_eq!(ler_ultima_nuget(misto, false), Some("1.5.0".into()));
        assert_eq!(ler_ultima_nuget(misto, true), Some("2.0.0-rc.2".into()));
        // A ordem da lista não importa.
        let fora = r#"{"versions":["1.10.0","1.9.0","1.2.0"]}"#;
        assert_eq!(ler_ultima_nuget(fora, false), Some("1.10.0".into()));
        assert_eq!(ler_ultima_nuget(r#"{"versions":[]}"#, true), None);
        assert_eq!(ler_ultima_nuget("não é json", true), None);
    }

    #[test]
    fn le_a_versao_do_dotnet_tool_list() {
        let saida = "ID do Pacote                Versão                 Comandos              \n\
-------------------------------------------------------------------------\n\
roslyn-language-server      5.13.0-1.26514.10      roslyn-language-server\n\
dotnet-ef                   9.0.1                  dotnet-ef\n";
        assert_eq!(
            ler_versao_dotnet_tool(saida, "roslyn-language-server"),
            Some("5.13.0-1.26514.10".into())
        );
        assert_eq!(
            ler_versao_dotnet_tool(saida, "Dotnet-EF"),
            Some("9.0.1".into())
        );
        assert_eq!(ler_versao_dotnet_tool(saida, "outra"), None);
        assert_eq!(ler_versao_dotnet_tool("", "x"), None);
    }

    #[test]
    fn so_aceita_id_de_pacote_seguro_na_url() {
        assert!(pacote_valido("roslyn-language-server"));
        assert!(pacote_valido("Microsoft.CodeAnalysis_2"));
        assert!(!pacote_valido(""));
        assert!(!pacote_valido("a/b"));
        assert!(!pacote_valido("a b"));
        assert!(!pacote_valido("a?x=1"));
    }

    #[test]
    fn cache_corrompido_ou_sem_permissao_nao_quebra() {
        let pasta = pasta_temporaria("corrompido");
        let arquivo = pasta.join("versoes.json");
        fs::write(&arquivo, "{ não é json").unwrap();
        let v = ultima_versao_com(&arquivo, 5, "rtk", || Some("1.0.0".into()));
        assert_eq!(v, Some("1.0.0".into()));
    }
}
