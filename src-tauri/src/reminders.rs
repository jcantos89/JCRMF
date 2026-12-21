//! Lembretes de tarefas: escolhe os que venceram e mostra notificações do sistema.
//!
//! Um laço em segundo plano consulta o banco a cada [`TICK`]. Cada lembrete é marcado como
//! mostrado *antes* de ir para a tela, para nunca aparecer duas vezes. Lembretes perdidos com o
//! app fechado ainda aparecem ao abrir, desde que o prazo não tenha passado há mais de
//! [`STALE_AFTER_HOURS`] horas (evita uma enxurrada de avisos velhos).
//! Nada é registrado no log além do id da tarefa (o título pode ter dados de clientes).

use std::time::Duration;

use chrono::{NaiveDateTime, Timelike};
use rusqlite::{params, Connection};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_notification::NotificationExt;

use crate::error::AppResult;
use crate::AppState;

pub const TICK: Duration = Duration::from_secs(20);
pub const STALE_AFTER_HOURS: i64 = 24;
const STAMP: &str = "%Y-%m-%dT%H:%M:%S";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueReminder {
    pub task_id: i64,
    pub title: String,
    pub client: Option<String>,
    pub due: NaiveDateTime,
}

/// O que vai para a tela (notificação do sistema e aviso dentro do app).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ReminderMessage {
    pub task_id: i64,
    pub title: String,
    pub body: String,
}

/// Lembretes cuja hora chegou: marca todos como mostrados e devolve os que ainda valem a pena.
pub fn take_due(conn: &Connection, now: NaiveDateTime) -> AppResult<Vec<DueReminder>> {
    let now_s = now.format("%Y-%m-%d %H:%M:%S").to_string();
    let mut stmt = conn.prepare(
        "SELECT t.id, t.title, c.name, t.due_date || ' ' || t.due_time
         FROM tasks t LEFT JOIN clients c ON c.id = t.client_id
         WHERE t.reminder_minutes IS NOT NULL AND t.reminder_sent_at IS NULL
           AND t.status <> 'Concluída' AND t.due_date IS NOT NULL AND t.due_time IS NOT NULL
           AND datetime(t.due_date || ' ' || t.due_time, '-' || t.reminder_minutes || ' minutes') <= ?1
         ORDER BY t.due_date, t.due_time, t.id",
    )?;
    let rows = stmt
        .query_map([&now_s], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, String>(3)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let stamp = now.format(STAMP).to_string();
    let mut out = Vec::new();
    for (task_id, title, client, due_s) in rows {
        conn.execute(
            "UPDATE tasks SET reminder_sent_at = ?1 WHERE id = ?2",
            params![stamp, task_id],
        )?;
        let Ok(due) = NaiveDateTime::parse_from_str(&due_s, "%Y-%m-%d %H:%M") else {
            continue;
        };
        if now - due > chrono::Duration::hours(STALE_AFTER_HOURS) {
            tracing::info!(task = task_id, "lembrete antigo descartado");
            continue;
        }
        out.push(DueReminder {
            task_id,
            title,
            client,
            due,
        });
    }
    Ok(out)
}

/// "hoje às 14:30", "amanhã às 09:00", "ontem às 18:00", "23/12 às 10:00".
pub fn when(due: NaiveDateTime, now: NaiveDateTime) -> String {
    let hm = format!("{:02}:{:02}", due.hour(), due.minute());
    match (due.date() - now.date()).num_days() {
        0 => format!("hoje às {hm}"),
        1 => format!("amanhã às {hm}"),
        -1 => format!("ontem às {hm}"),
        _ => format!("{} às {hm}", due.format("%d/%m")),
    }
}

/// "5 min", "1 h", "1 h 30 min", "2 dias".
pub fn span(minutes: i64) -> String {
    let m = minutes.max(1);
    if m < 60 {
        return format!("{m} min");
    }
    if m < 24 * 60 {
        let (h, r) = (m / 60, m % 60);
        return if r == 0 {
            format!("{h} h")
        } else {
            format!("{h} h {r} min")
        };
    }
    let d = (m + 12 * 60) / (24 * 60); // arredonda
    if d == 1 {
        "1 dia".into()
    } else {
        format!("{d} dias")
    }
}

pub fn message(r: &DueReminder, now: NaiveDateTime) -> ReminderMessage {
    let left = (r.due - now).num_minutes();
    let mut body = if r.due <= now {
        format!("Prazo era {} — tarefa atrasada.", when(r.due, now))
    } else {
        // segundos de sobra contam como minuto cheio: "em 15 min", não "em 14 min"
        let left = if (r.due - now).num_seconds() % 60 > 0 {
            left + 1
        } else {
            left
        };
        format!("Prazo {} (em {}).", when(r.due, now), span(left))
    };
    if let Some(c) = &r.client {
        body.push_str(&format!("\nCliente: {c}"));
    }
    ReminderMessage {
        task_id: r.task_id,
        title: format!("Lembrete: {}", r.title),
        body,
    }
}

/// Mostra uma notificação do sistema e avisa a janela (que mostra um aviso se estiver aberta).
pub fn show<R: Runtime>(app: &AppHandle<R>, m: &ReminderMessage) {
    let id = i32::try_from(m.task_id).unwrap_or(0);
    if let Err(e) = app
        .notification()
        .builder()
        .id(id)
        .title(&m.title)
        .body(&m.body)
        .show()
    {
        tracing::warn!(task = m.task_id, error = %e, "falha ao mostrar notificação");
    }
    let _ = app.emit("reminder", m);
}

fn tick<R: Runtime>(app: &AppHandle<R>) {
    let now = chrono::Local::now().naive_local();
    let due = {
        let state = app.state::<AppState>();
        let conn = match state.db.conn() {
            Ok(c) => c,
            Err(e) => {
                tracing::warn!(error = ?e, "lembretes: banco indisponível");
                return;
            }
        };
        match take_due(&conn, now) {
            Ok(d) => d,
            Err(e) => {
                tracing::warn!(error = ?e, "lembretes: falha na consulta");
                return;
            }
        }
    };
    for r in &due {
        tracing::info!(task = r.task_id, "lembrete mostrado");
        show(app, &message(r, now));
    }
}

/// Inicia o laço de lembretes. A thread termina junto com o processo.
pub fn start<R: Runtime>(app: AppHandle<R>) {
    let spawned = std::thread::Builder::new()
        .name("lembretes".into())
        .spawn(move || {
            std::thread::sleep(Duration::from_secs(3));
            loop {
                tick(&app);
                std::thread::sleep(TICK);
            }
        });
    if let Err(e) = spawned {
        tracing::error!(error = %e, "não foi possível iniciar os lembretes");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    fn at(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap()
    }

    fn setup() -> Db {
        let db = Db::open_in_memory().unwrap();
        db.conn()
            .unwrap()
            .execute_batch(
                "INSERT INTO clients (id, kind, name) VALUES (1, 'PF', 'Ana Costa');
                 INSERT INTO tasks (id, title, client_id, due_date, due_time, reminder_minutes, status) VALUES
                   (1, 'Audiência',  1,    '2026-12-21', '14:30', 15,    'Pendente'),
                   (2, 'Protocolo',  NULL, '2026-12-22', '10:00', 1440,  'Pendente'),
                   (3, 'Concluída',  NULL, '2026-12-21', '14:30', 15,    'Concluída'),
                   (4, 'Sem aviso',  NULL, '2026-12-21', '14:30', NULL,  'Pendente'),
                   (5, 'Velha',      NULL, '2026-12-01', '09:00', 60,    'Pendente'),
                   (6, 'Semana',     NULL, '2026-12-28', '14:30', 10080, 'Em andamento');",
            )
            .unwrap();
        db
    }

    fn ids(v: &[DueReminder]) -> Vec<i64> {
        v.iter().map(|r| r.task_id).collect()
    }

    #[test]
    fn fires_once_at_the_right_time() {
        let db = setup();
        let c = db.conn().unwrap();
        // 14:14 — só a véspera do protocolo (22/12 10:00 − 1 dia); falta 1 min para a audiência;
        // a "Velha" (prazo há 20 dias) é descartada, mas marcada
        assert_eq!(ids(&take_due(&c, at("2026-12-21 14:14")).unwrap()), vec![2]);
        let old: Option<String> = c
            .query_row("SELECT reminder_sent_at FROM tasks WHERE id = 5", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert!(old.is_some());
        // 14:15 — chega a hora da audiência
        assert_eq!(ids(&take_due(&c, at("2026-12-21 14:15")).unwrap()), vec![1]);
        // não repete
        assert!(take_due(&c, at("2026-12-21 14:16")).unwrap().is_empty());
        // 14:30 — uma semana antes de 28/12 14:30 (status "Em andamento" também avisa)
        assert_eq!(ids(&take_due(&c, at("2026-12-21 14:30")).unwrap()), vec![6]);
    }

    #[test]
    fn day_before_and_completed_tasks() {
        let db = setup();
        let c = db.conn().unwrap();
        assert_eq!(
            ids(&take_due(&c, at("2026-12-21 09:59")).unwrap()),
            Vec::<i64>::new()
        );
        assert_eq!(ids(&take_due(&c, at("2026-12-21 10:00")).unwrap()), vec![2]);
        // concluída e sem lembrete nunca aparecem
        let all = take_due(&c, at("2026-12-31 00:00")).unwrap();
        assert!(!ids(&all).contains(&3) && !ids(&all).contains(&4));
    }

    #[test]
    fn messages() {
        let r = DueReminder {
            task_id: 1,
            title: "Audiência".into(),
            client: Some("Ana Costa".into()),
            due: at("2026-12-21 14:30"),
        };
        let m = message(&r, at("2026-12-21 14:15"));
        assert_eq!(m.title, "Lembrete: Audiência");
        assert_eq!(
            m.body,
            "Prazo hoje às 14:30 (em 15 min).\nCliente: Ana Costa"
        );
        let m = message(&r, at("2026-12-20 14:30"));
        assert_eq!(
            m.body,
            "Prazo amanhã às 14:30 (em 1 dia).\nCliente: Ana Costa"
        );
        let m = message(&r, at("2026-12-21 15:00"));
        assert!(m
            .body
            .starts_with("Prazo era hoje às 14:30 — tarefa atrasada."));
        assert_eq!(
            when(at("2026-12-28 09:00"), at("2026-12-21 09:00")),
            "28/12 às 09:00"
        );
        assert_eq!(span(90), "1 h 30 min");
        assert_eq!(span(300), "5 h");
        assert_eq!(span(10080), "7 dias");
    }
}
