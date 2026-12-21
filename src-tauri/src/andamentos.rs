//! Sincronização das publicações do DJEN (aba Andamentos).
//!
//! Busca, para cada advogado ativo com OAB e UF, as publicações do intervalo pedido
//! (de todos os tribunais) e grava localmente. Roda pelo botão "Atualizar" e uma vez
//! por dia ao abrir o app, em segundo plano.

use std::sync::atomic::{AtomicBool, Ordering};

use chrono::{Duration, Local, NaiveDate};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::db::{lawyers, publications, settings};
use crate::djen;
use crate::error::{AppError, AppResult};
use crate::AppState;

/// Última data (AAAA-MM-DD) até a qual o DJEN foi consultado.
pub const LAST_SYNC_KEY: &str = "djen_last_sync";
/// Intervalo máximo de uma consulta manual.
pub const MAX_RANGE_DAYS: i64 = 366;
/// A busca é feita em janelas menores para não estourar a paginação da API.
const WINDOW_DAYS: i64 = 30;
/// Primeira busca automática: últimos dias.
const FIRST_SYNC_DAYS: i64 = 15;

static RUNNING: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Serialize, Clone, Default, PartialEq, Eq)]
pub struct SyncResult {
    /// Publicações recebidas da API (somando advogados).
    pub fetched: usize,
    /// Publicações inéditas gravadas.
    pub new: usize,
    /// Advogados consultados.
    pub lawyers: usize,
    /// Advogados cuja consulta falhou (nome: motivo).
    pub errors: Vec<String>,
    pub date_from: String,
    pub date_to: String,
}

fn parse(d: &str) -> AppResult<NaiveDate> {
    NaiveDate::parse_from_str(d.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::validation("Data inválida."))
}

/// Confere o intervalo e o divide em janelas de até [`WINDOW_DAYS`] dias.
pub fn windows(from: &str, to: &str, today: NaiveDate) -> AppResult<Vec<(String, String)>> {
    let from = parse(from)?;
    let to = parse(to)?;
    if from > to {
        return Err(AppError::validation(
            "A data inicial não pode ser depois da final.",
        ));
    }
    if to > today {
        return Err(AppError::validation(
            "O DJEN só tem publicações até hoje: ajuste a data final.",
        ));
    }
    if (to - from).num_days() >= MAX_RANGE_DAYS {
        return Err(AppError::validation(
            "Escolha um intervalo de até 1 ano para buscar no DJEN.",
        ));
    }
    let mut out = Vec::new();
    let mut start = from;
    while start <= to {
        let end = (start + Duration::days(WINDOW_DAYS - 1)).min(to);
        out.push((start.to_string(), end.to_string()));
        start = end + Duration::days(1);
    }
    Ok(out)
}

/// Intervalo da busca automática do dia, ou `None` se já foi feita hoje.
pub fn auto_range(last_sync: Option<&str>, today: NaiveDate) -> Option<(String, String)> {
    let last = last_sync.and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok());
    let from = match last {
        Some(d) if d >= today => return None,
        // repete o último dia (publicações do fim do dia) e limita a ~um mês de atraso
        Some(d) => d.max(today - Duration::days(WINDOW_DAYS)),
        None => today - Duration::days(FIRST_SYNC_DAYS),
    };
    Some((from.to_string(), today.to_string()))
}

struct Target {
    id: i64,
    name: String,
    oab: String,
    uf: String,
}

fn targets(app: &AppHandle) -> AppResult<Vec<Target>> {
    let state = app.state::<AppState>();
    let conn = state.db.conn()?;
    Ok(lawyers::list(&conn, true)?
        .into_iter()
        .filter(|l| l.active)
        .filter_map(|l| {
            let oab = djen::oab_number(l.oab.as_deref()?);
            let uf = l.oab_uf?;
            (!oab.is_empty() && uf.len() == 2).then_some(Target {
                id: l.id,
                name: l.name,
                oab,
                uf,
            })
        })
        .collect())
}

/// Busca e grava. Só uma sincronização por vez.
pub async fn sync(app: &AppHandle, from: &str, to: &str) -> AppResult<SyncResult> {
    let today = Local::now().date_naive();
    let chunks = windows(from, to, today)?;
    let lawyers = targets(app)?;
    if lawyers.is_empty() {
        return Err(AppError::validation(
            "Cadastre o número da OAB e a UF dos advogados em Configurações para buscar no DJEN.",
        ));
    }
    if RUNNING.swap(true, Ordering::SeqCst) {
        return Err(AppError::validation(
            "Já existe uma busca no DJEN em andamento. Aguarde terminar.",
        ));
    }
    let result = run(app, &chunks, &lawyers, from, to).await;
    RUNNING.store(false, Ordering::SeqCst);
    let r = result?;
    if r.errors.len() < r.lawyers && to == today.to_string() {
        let state = app.state::<AppState>();
        let conn = state.db.conn()?;
        settings::set_internal(&conn, LAST_SYNC_KEY, to)?;
    }
    tracing::info!(
        fetched = r.fetched,
        new = r.new,
        lawyers = r.lawyers,
        errors = r.errors.len(),
        "DJEN sincronizado"
    );
    let _ = app.emit("publications-synced", &r);
    Ok(r)
}

async fn run(
    app: &AppHandle,
    chunks: &[(String, String)],
    lawyers: &[Target],
    from: &str,
    to: &str,
) -> AppResult<SyncResult> {
    let client = djen::client()?;
    let mut r = SyncResult {
        lawyers: lawyers.len(),
        date_from: from.to_string(),
        date_to: to.to_string(),
        ..Default::default()
    };
    let mut first_error = None;
    for l in lawyers {
        let mut items = Vec::new();
        let mut failed = None;
        for (a, b) in chunks {
            match djen::fetch(&client, &l.oab, &l.uf, a, b).await {
                Ok(mut found) => items.append(&mut found),
                Err(e) => {
                    failed = Some(e);
                    break;
                }
            }
        }
        if let Some(e) = failed {
            r.errors.push(format!("{}: {e}", l.name));
            first_error.get_or_insert(e);
            continue;
        }
        r.fetched += items.len();
        let state = app.state::<AppState>();
        let conn = state.db.conn()?;
        let tx = conn.unchecked_transaction()?;
        for item in &items {
            if publications::upsert(&tx, item, l.id)? {
                r.new += 1;
            }
        }
        tx.commit()?;
    }
    match first_error {
        // nenhum advogado deu certo: mostra o motivo direto
        Some(e) if r.errors.len() == r.lawyers => Err(e),
        _ => Ok(r),
    }
}

/// Busca automática uma vez por dia, em segundo plano, ao abrir o app.
pub fn start_daily(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        // deixa a janela abrir primeiro
        tokio::time::sleep(std::time::Duration::from_secs(8)).await;
        let today = Local::now().date_naive();
        let last = {
            let state = app.state::<AppState>();
            let Ok(conn) = state.db.conn() else { return };
            settings::get(&conn, LAST_SYNC_KEY).ok().flatten()
        };
        let Some((from, to)) = auto_range(last.as_deref(), today) else {
            return;
        };
        match targets(&app) {
            Ok(t) if !t.is_empty() => {}
            _ => return,
        }
        if let Err(e) = sync(&app, &from, &to).await {
            tracing::info!(error = %e, "busca automática no DJEN não concluída");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn splits_ranges() {
        let today = d("2026-12-21");
        assert_eq!(
            windows("2026-12-21", "2026-12-21", today).unwrap(),
            vec![("2026-12-21".into(), "2026-12-21".into())]
        );
        let w = windows("2026-10-01", "2026-12-21", today).unwrap();
        assert_eq!(w.len(), 3);
        assert_eq!(w[0], ("2026-10-01".into(), "2026-10-30".into()));
        assert_eq!(w[1].0, "2026-10-31");
        assert_eq!(w[2].1, "2026-12-21");
        assert!(windows("2026-12-22", "2026-12-21", today).is_err());
        assert!(windows("2026-12-01", "2026-12-22", today).is_err());
        assert!(windows("2025-12-20", "2026-12-21", today).is_err());
        assert!(windows("2025-12-21", "2026-12-20", today).is_ok());
        assert!(windows("21/12/2026", "2026-12-21", today).is_err());
    }

    #[test]
    fn daily_range() {
        let today = d("2026-12-21");
        assert_eq!(
            auto_range(None, today),
            Some(("2026-12-06".into(), "2026-12-21".into()))
        );
        assert_eq!(auto_range(Some("2026-12-21"), today), None);
        assert_eq!(
            auto_range(Some("2026-12-18"), today),
            Some(("2026-12-18".into(), "2026-12-21".into()))
        );
        assert_eq!(
            auto_range(Some("2026-01-01"), today),
            Some(("2026-11-21".into(), "2026-12-21".into()))
        );
        assert_eq!(
            auto_range(Some("lixo"), today),
            Some(("2026-12-06".into(), "2026-12-21".into()))
        );
    }
}
