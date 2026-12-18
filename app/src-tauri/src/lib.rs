mod acoes;
mod base;
mod externos;
mod maquina;
mod packs;
mod perfis;
mod versoes;

use std::path::PathBuf;

fn home() -> Result<PathBuf, String> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| "variável HOME não definida".to_string())
}

#[tauri::command]
async fn checar_maquina() -> Result<Vec<maquina::Checagem>, String> {
    let home = home()?;
    // Os comandos externos bloqueiam; fora da thread da interface.
    tauri::async_runtime::spawn_blocking(move || maquina::checar(&home))
        .await
        .map_err(|e| e.to_string())
}

/// A interface manda só os ids; o comando sai da tabela de `acoes`.
#[tauri::command]
async fn executar_acao(item: String, acao: String) -> Result<acoes::Resultado, String> {
    let home = home()?;
    tauri::async_runtime::spawn_blocking(move || {
        let checagens = maquina::checar(&home);
        let escolhida = acoes::resolver(&checagens, &item, &acao)?;
        acoes::executar(&home, escolhida)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[derive(serde::Serialize)]
struct EstadoBase {
    links: Vec<base::Link>,
    diferencas: Vec<base::Diferenca>,
    dotfiles_existe: bool,
}

#[tauri::command]
async fn estado_base(perfil: String) -> Result<EstadoBase, String> {
    let home = home()?;
    tauri::async_runtime::spawn_blocking(move || {
        let perfil = perfis::resolver(&home, &perfil)?;
        let claude_dir = perfil.pasta;
        let dotfiles = home.join("dotfiles");
        let dotfiles_existe = dotfiles.is_dir();
        if !dotfiles_existe {
            return Ok(EstadoBase {
                links: vec![],
                diferencas: vec![],
                dotfiles_existe,
            });
        }
        Ok(EstadoBase {
            links: base::estado_links(&dotfiles, &claude_dir),
            diferencas: base::diff_settings(&dotfiles, &claude_dir, &perfil.nome)?,
            dotfiles_existe,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn aplicar_base(perfil: String) -> Result<Vec<String>, String> {
    let home = home()?;
    tauri::async_runtime::spawn_blocking(move || {
        let perfil = perfis::resolver(&home, &perfil)?;
        let agora = base::agora()?;
        base::aplicar_base(&home.join("dotfiles"), &perfil.pasta, &perfil.nome, &agora)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn listar_perfis() -> Result<Vec<perfis::Perfil>, String> {
    let home = home()?;
    tauri::async_runtime::spawn_blocking(move || perfis::listar(&home))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn perfil_inicial() -> Result<String, String> {
    let home = home()?;
    tauri::async_runtime::spawn_blocking(move || perfis::inicial(&home))
        .await
        .map_err(|e| e.to_string())
}

#[derive(serde::Serialize)]
struct CriacaoPerfil {
    perfil: perfis::Perfil,
    log: Vec<String>,
}

/// `nome` é só o sufixo: `freela` cria o perfil `claude-freela`.
#[tauri::command]
async fn criar_perfil(nome: String) -> Result<CriacaoPerfil, String> {
    let home = home()?;
    tauri::async_runtime::spawn_blocking(move || {
        let agora = base::agora()?;
        let (perfil, log) = perfis::criar(&home, &home.join("dotfiles"), &nome, &agora)?;
        Ok(CriacaoPerfil { perfil, log })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn abrir_login_perfil(perfil: String) -> Result<(), String> {
    let home = home()?;
    tauri::async_runtime::spawn_blocking(move || {
        let perfil = perfis::resolver(&home, &perfil)?;
        base::abrir_terminal(&home, &perfis::script_login(&perfil))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn clonar_dotfiles() -> Result<String, String> {
    let home = home()?;
    tauri::async_runtime::spawn_blocking(move || base::clonar(&home))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn abrir_login_github() -> Result<(), String> {
    let home = home()?;
    tauri::async_runtime::spawn_blocking(move || base::abrir_login_github(&home))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn listar_packs(perfil: String) -> Result<Vec<packs::Pack>, String> {
    let home = home()?;
    tauri::async_runtime::spawn_blocking(move || {
        let perfil = perfis::resolver(&home, &perfil)?;
        packs::listar_packs(&home.join("dotfiles"), &home, &perfil)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn listar_projetos(perfil: String) -> Result<Vec<packs::Projeto>, String> {
    let home = home()?;
    tauri::async_runtime::spawn_blocking(move || {
        let perfil = perfis::resolver(&home, &perfil)?;
        let packs = packs::listar_packs(&home.join("dotfiles"), &home, &perfil)?;
        let versoes = packs::ler_versoes(
            &home.join("dotfiles"),
            &perfil.pasta.join("plugins/installed_plugins.json"),
        );
        Ok(packs::listar_projetos(
            &home.join("dev"),
            &packs::mapa_ids(&packs),
            &versoes,
        ))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn adicionar_pack_externo(entrada: externos::PackExterno) -> Result<(), String> {
    let home = home()?;
    tauri::async_runtime::spawn_blocking(move || {
        let internos = packs::nomes_internos(&home.join("dotfiles"))?;
        externos::adicionar(&externos::caminho(&home), entrada, &internos)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Só apaga o cadastro local; o plugin continua instalado onde estiver.
#[tauri::command]
async fn remover_pack_externo(nome: String) -> Result<(), String> {
    let home = home()?;
    tauri::async_runtime::spawn_blocking(move || {
        externos::remover(&externos::caminho(&home), &nome)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn ativar_pack(perfil: String, pack: String, projeto: String) -> Result<Vec<String>, String> {
    let home = home()?;
    tauri::async_runtime::spawn_blocking(move || {
        let perfil = perfis::resolver(&home, &perfil)?;
        packs::ativar(
            &home.join("dotfiles"),
            &home.join("dev"),
            &home,
            &perfil,
            &pack,
            &projeto,
        )
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn desativar_pack(
    perfil: String,
    pack: String,
    projeto: String,
) -> Result<Vec<String>, String> {
    let home = home()?;
    tauri::async_runtime::spawn_blocking(move || {
        let perfil = perfis::resolver(&home, &perfil)?;
        packs::desativar(
            &home.join("dotfiles"),
            &home.join("dev"),
            &home,
            &perfil,
            &pack,
            &projeto,
        )
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn atualizar_marketplace_pack(perfil: String, pack: String) -> Result<Vec<String>, String> {
    let home = home()?;
    tauri::async_runtime::spawn_blocking(move || {
        let perfil = perfis::resolver(&home, &perfil)?;
        packs::atualizar_marketplace(&home.join("dotfiles"), &home, &perfil, &pack)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn atualizar_pack(
    perfil: String,
    pack: String,
    projeto: String,
) -> Result<Vec<String>, String> {
    let home = home()?;
    tauri::async_runtime::spawn_blocking(move || {
        let perfil = perfis::resolver(&home, &perfil)?;
        packs::atualizar(
            &home.join("dotfiles"),
            &home.join("dev"),
            &home,
            &perfil,
            &pack,
            &projeto,
        )
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn instalar_requisito(pack: String, id: String) -> Result<Vec<String>, String> {
    let home = home()?;
    tauri::async_runtime::spawn_blocking(move || {
        packs::instalar_requisito(&home.join("dotfiles"), &home, &pack, &id)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            checar_maquina,
            executar_acao,
            estado_base,
            aplicar_base,
            listar_perfis,
            perfil_inicial,
            criar_perfil,
            abrir_login_perfil,
            clonar_dotfiles,
            abrir_login_github,
            listar_packs,
            listar_projetos,
            ativar_pack,
            desativar_pack,
            atualizar_marketplace_pack,
            atualizar_pack,
            instalar_requisito,
            adicionar_pack_externo,
            remover_pack_externo
        ])
        .run(tauri::generate_context!())
        .expect("falha ao iniciar o app");
}
