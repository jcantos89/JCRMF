//! Repositório de tarefas.

use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

use crate::domain::legal;
use crate::error::{AppError, AppResult};

pub const PRIORITIES: [&str; 4] = ["Baixa", "Média", "Alta", "Urgente"];
pub const STATUSES: [&str; 3] = ["Pendente", "Em andamento", "Concluída"];

#[derive(Debug, Serialize, Clone)]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub description: Option<String>,
    pub due_date: Option<String>,
    /// 'HH:MM'
    pub due_time: Option<String>,
    /// Antecedência do lembrete em minutos (um de [`REMINDER_MINUTES`]).
    pub reminder_minutes: Option<i64>,
    pub reminder_sent_at: Option<String>,
    pub priority: String,
    pub status: String,
    pub case_id: Option<i64>,
    pub case_number: Option<String>,
    pub client_id: Option<i64>,
    pub client_name: Option<String>,
    pub assigned_to: Option<i64>,
    pub assignee_name: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct TaskInput {
    pub title: String,
    pub description: Option<String>,
    pub due_date: Option<String>,
    #[serde(default)]
    pub due_time: Option<String>,
    #[serde(default)]
    pub reminder_minutes: Option<i64>,
    pub priority: String,
    pub status: String,
    pub case_id: Option<i64>,
    pub client_id: Option<i64>,
    pub assigned_to: Option<i64>,
}

#[derive(Debug, Deserialize, Default)]
pub struct TaskFilter {
    pub query: Option<String>,
    pub status: Option<String>,
    pub priority: Option<String>,
    pub assigned_to: Option<i64>,
    pub case_id: Option<i64>,
    pub client_id: Option<i64>,
    /// Inclui concluídas (padrão: não).
    #[serde(default)]
    pub include_done: bool,
}

/// Antecedências aceitas para o lembrete: 5–30 min, 1 h, 5 h, 1 dia, 1 semana.
pub const REMINDER_MINUTES: [i64; 10] = [5, 10, 15, 20, 25, 30, 60, 300, 1440, 10080];

fn clean(s: Option<String>) -> Option<String> {
    s.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

fn exists(conn: &Connection, table: &str, id: i64) -> AppResult<bool> {
    // `table` vem só de literais internos, nunca do usuário.
    Ok(conn
        .query_row(
            &format!("SELECT 1 FROM {table} WHERE id = ?1"),
            [id],
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}

pub fn validate(conn: &Connection, input: TaskInput) -> AppResult<TaskInput> {
    let title = input.title.split_whitespace().collect::<Vec<_>>().join(" ");
    if title.is_empty() {
        return Err(AppError::validation("Informe o título da tarefa."));
    }
    if title.chars().count() > 200 {
        return Err(AppError::validation(
            "Título muito longo (máx. 200 caracteres).",
        ));
    }
    if !PRIORITIES.contains(&input.priority.as_str()) {
        return Err(AppError::validation("Prioridade inválida."));
    }
    if !STATUSES.contains(&input.status.as_str()) {
        return Err(AppError::validation("Status inválido."));
    }
    let due_date = match clean(input.due_date) {
        None => None,
        Some(d) => Some(
            legal::parse_iso_date(&d)
                .ok_or_else(|| AppError::validation("Prazo inválido."))?
                .format("%Y-%m-%d")
                .to_string(),
        ),
    };
    let due_time = match clean(input.due_time) {
        None => None,
        Some(t) => Some(
            chrono::NaiveTime::parse_from_str(&t, "%H:%M")
                .map_err(|_| AppError::validation("Hora inválida. Use HH:MM, por exemplo 14:30."))?
                .format("%H:%M")
                .to_string(),
        ),
    };
    if due_time.is_some() && due_date.is_none() {
        return Err(AppError::validation(
            "Informe a data do prazo para usar a hora.",
        ));
    }
    if let Some(m) = input.reminder_minutes {
        if !REMINDER_MINUTES.contains(&m) {
            return Err(AppError::validation("Antecedência do lembrete inválida."));
        }
        if due_date.is_none() || due_time.is_none() {
            return Err(AppError::validation(
                "Para o lembrete, informe a data e a hora do prazo.",
            ));
        }
    }

    let mut client_id = input.client_id;
    if let Some(case_id) = input.case_id {
        // Tarefa de processo herda o cliente do processo (mantém os vínculos coerentes).
        let case_client: Option<i64> = conn
            .query_row(
                "SELECT client_id FROM cases WHERE id = ?1",
                [case_id],
                |r| r.get(0),
            )
            .optional()?;
        match case_client {
            None => return Err(AppError::validation("Processo não encontrado.")),
            Some(c) => client_id = Some(c),
        }
    } else if let Some(c) = client_id {
        if !exists(conn, "clients", c)? {
            return Err(AppError::validation("Cliente não encontrado."));
        }
    }
    if let Some(l) = input.assigned_to {
        if !exists(conn, "lawyers", l)? {
            return Err(AppError::validation("Responsável não encontrado."));
        }
    }

    Ok(TaskInput {
        title,
        description: clean(input.description),
        due_date,
        due_time,
        reminder_minutes: input.reminder_minutes,
        priority: input.priority,
        status: input.status,
        case_id: input.case_id,
        client_id,
        assigned_to: input.assigned_to,
    })
}

const SELECT: &str =
    "SELECT t.id, t.title, t.description, t.due_date, t.priority, t.status, t.case_id, k.number,
        t.client_id, c.name, t.assigned_to, l.name, t.created_at,
        t.due_time, t.reminder_minutes, t.reminder_sent_at
     FROM tasks t
     LEFT JOIN cases k ON k.id = t.case_id
     LEFT JOIN clients c ON c.id = t.client_id
     LEFT JOIN lawyers l ON l.id = t.assigned_to";

fn map(r: &Row<'_>) -> rusqlite::Result<Task> {
    Ok(Task {
        id: r.get(0)?,
        title: r.get(1)?,
        description: r.get(2)?,
        due_date: r.get(3)?,
        priority: r.get(4)?,
        status: r.get(5)?,
        case_id: r.get(6)?,
        case_number: r.get(7)?,
        client_id: r.get(8)?,
        client_name: r.get(9)?,
        assigned_to: r.get(10)?,
        assignee_name: r.get(11)?,
        created_at: r.get(12)?,
        due_time: r.get(13)?,
        reminder_minutes: r.get(14)?,
        reminder_sent_at: r.get(15)?,
    })
}

pub fn get(conn: &Connection, id: i64) -> AppResult<Task> {
    Ok(conn.query_row(&format!("{SELECT} WHERE t.id = ?1"), [id], map)?)
}

pub fn create(conn: &Connection, input: TaskInput) -> AppResult<Task> {
    let t = validate(conn, input)?;
    conn.execute(
        "INSERT INTO tasks (title, description, due_date, priority, status, case_id, client_id, assigned_to,
                            due_time, reminder_minutes)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![t.title, t.description, t.due_date, t.priority, t.status, t.case_id, t.client_id, t.assigned_to,
                t.due_time, t.reminder_minutes],
    )?;
    get(conn, conn.last_insert_rowid())
}

pub fn update(conn: &Connection, id: i64, input: TaskInput) -> AppResult<Task> {
    let t = validate(conn, input)?;
    let n = conn.execute(
        // Prazo ou antecedência mudaram → o lembrete volta a valer (o lado direito lê os valores antigos).
        "UPDATE tasks SET title=?1, description=?2, due_date=?3, priority=?4, status=?5, case_id=?6, client_id=?7,
                assigned_to=?8, due_time=?10, reminder_minutes=?11,
                reminder_sent_at = CASE WHEN due_date IS ?3 AND due_time IS ?10 AND reminder_minutes IS ?11
                                        THEN reminder_sent_at END
         WHERE id=?9",
        params![t.title, t.description, t.due_date, t.priority, t.status, t.case_id, t.client_id, t.assigned_to, id,
                t.due_time, t.reminder_minutes],
    )?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    get(conn, id)
}

pub fn set_status(conn: &Connection, id: i64, status: &str) -> AppResult<Task> {
    if !STATUSES.contains(&status) {
        return Err(AppError::validation("Status inválido."));
    }
    let n = conn.execute(
        "UPDATE tasks SET status = ?1 WHERE id = ?2",
        params![status, id],
    )?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    get(conn, id)
}

pub fn delete(conn: &Connection, id: i64) -> AppResult<()> {
    let n = conn.execute("DELETE FROM tasks WHERE id = ?1", [id])?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

pub fn list(conn: &Connection, f: &TaskFilter) -> AppResult<Vec<Task>> {
    let q = f.query.as_deref().map(str::trim).unwrap_or("");
    let like = if q.is_empty() {
        "%".to_string()
    } else {
        format!(
            "%{}%",
            q.replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_")
        )
    };
    let status = f.status.as_deref().filter(|s| STATUSES.contains(s));
    let priority = f.priority.as_deref().filter(|s| PRIORITIES.contains(s));
    let include_done = f.include_done || status == Some("Concluída");

    let sql = format!(
        "{SELECT}
         WHERE (?1 IS NULL OR t.status = ?1)
           AND (?2 IS NULL OR t.priority = ?2)
           AND (?3 IS NULL OR t.assigned_to = ?3)
           AND (?4 IS NULL OR t.case_id = ?4)
           AND (?5 IS NULL OR t.client_id = ?5 OR t.case_id IN (SELECT id FROM cases WHERE client_id = ?5))
           AND (?6 = 1 OR t.status <> 'Concluída')
           AND (t.title LIKE ?7 ESCAPE '\\' OR t.description LIKE ?7 ESCAPE '\\' OR c.name LIKE ?7 ESCAPE '\\')
         ORDER BY (t.status = 'Concluída'), t.due_date IS NULL, t.due_date, t.due_time IS NULL, t.due_time,
                  CASE t.priority WHEN 'Urgente' THEN 0 WHEN 'Alta' THEN 1 WHEN 'Média' THEN 2 ELSE 3 END,
                  t.id
         LIMIT 5000"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(
        params![
            status,
            priority,
            f.assigned_to,
            f.case_id,
            f.client_id,
            include_done,
            like
        ],
        map,
    )?;
    Ok(rows.collect::<Result<_, _>>()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    fn setup() -> Db {
        let db = Db::open_in_memory().unwrap();
        {
            let c = db.conn().unwrap();
            c.execute_batch(
                "INSERT INTO clients (id, kind, name) VALUES (1, 'PF', 'Ana'), (2, 'PF', 'Bruno');
                 INSERT INTO cases (id, client_id, area, number) VALUES (10, 1, 'Cível', '00000011120248260100');
                 INSERT INTO lawyers (id, name) VALUES (1, 'Dra. Helena');",
            )
            .unwrap();
        }
        db
    }

    fn t(title: &str) -> TaskInput {
        TaskInput {
            title: title.into(),
            priority: "Média".into(),
            status: "Pendente".into(),
            ..Default::default()
        }
    }

    #[test]
    fn create_and_inherit_client_from_case() {
        let db = setup();
        let c = db.conn().unwrap();
        let task = create(
            &c,
            TaskInput {
                case_id: Some(10),
                client_id: Some(2), // inconsistente de propósito → corrigido
                assigned_to: Some(1),
                due_date: Some("2026-12-21".into()),
                ..t("  Protocolar   recurso ")
            },
        )
        .unwrap();
        assert_eq!(task.title, "Protocolar recurso");
        assert_eq!(task.client_id, Some(1));
        assert_eq!(task.client_name.as_deref(), Some("Ana"));
        assert_eq!(task.assignee_name.as_deref(), Some("Dra. Helena"));
        assert!(task.case_number.is_some());
    }

    #[test]
    fn time_and_reminder() {
        let db = setup();
        let c = db.conn().unwrap();
        let with = |date: Option<&str>, time: Option<&str>, rem: Option<i64>| TaskInput {
            due_date: date.map(Into::into),
            due_time: time.map(Into::into),
            reminder_minutes: rem,
            ..t("Audiência")
        };
        // hora sem data, lembrete sem hora, antecedência fora da lista, hora inválida
        assert!(create(&c, with(None, Some("10:00"), None)).is_err());
        assert!(create(&c, with(Some("2026-12-21"), None, Some(15))).is_err());
        assert!(create(&c, with(Some("2026-12-21"), Some("10:00"), Some(7))).is_err());
        assert!(create(&c, with(Some("2026-12-21"), Some("25:00"), None)).is_err());

        let task = create(&c, with(Some("2026-12-21"), Some("9:05"), Some(60))).unwrap();
        assert_eq!(task.due_time.as_deref(), Some("09:05"));
        assert_eq!(task.reminder_minutes, Some(60));

        // lembrete já mostrado: editar só o título mantém; mudar a hora rearma
        c.execute(
            "UPDATE tasks SET reminder_sent_at = '2026-12-21T08:05:00'",
            [],
        )
        .unwrap();
        let same = update(
            &c,
            task.id,
            with(Some("2026-12-21"), Some("09:05"), Some(60)),
        )
        .unwrap();
        assert!(same.reminder_sent_at.is_some());
        let moved = update(
            &c,
            task.id,
            with(Some("2026-12-21"), Some("11:00"), Some(60)),
        )
        .unwrap();
        assert!(moved.reminder_sent_at.is_none());
    }

    #[test]
    fn validation() {
        let db = setup();
        let c = db.conn().unwrap();
        assert!(create(&c, t("  ")).is_err());
        assert!(create(
            &c,
            TaskInput {
                priority: "Máxima".into(),
                ..t("x")
            }
        )
        .is_err());
        assert!(create(
            &c,
            TaskInput {
                status: "Feita".into(),
                ..t("x")
            }
        )
        .is_err());
        assert!(create(
            &c,
            TaskInput {
                due_date: Some("2026-13-01".into()),
                ..t("x")
            }
        )
        .is_err());
        assert!(create(
            &c,
            TaskInput {
                case_id: Some(99),
                ..t("x")
            }
        )
        .is_err());
        assert!(create(
            &c,
            TaskInput {
                client_id: Some(99),
                ..t("x")
            }
        )
        .is_err());
        assert!(create(
            &c,
            TaskInput {
                assigned_to: Some(99),
                ..t("x")
            }
        )
        .is_err());
    }

    #[test]
    fn list_orders_by_due_and_hides_done() {
        let db = setup();
        let c = db.conn().unwrap();
        let a = create(
            &c,
            TaskInput {
                due_date: Some("2026-12-25".into()),
                ..t("B depois")
            },
        )
        .unwrap();
        let b = create(
            &c,
            TaskInput {
                due_date: Some("2026-12-20".into()),
                ..t("A antes")
            },
        )
        .unwrap();
        let none = create(&c, t("Sem prazo")).unwrap();
        let ids: Vec<i64> = list(&c, &TaskFilter::default())
            .unwrap()
            .iter()
            .map(|x| x.id)
            .collect();
        assert_eq!(ids, vec![b.id, a.id, none.id]);

        set_status(&c, b.id, "Concluída").unwrap();
        assert_eq!(list(&c, &TaskFilter::default()).unwrap().len(), 2);
        assert_eq!(
            list(
                &c,
                &TaskFilter {
                    include_done: true,
                    ..Default::default()
                }
            )
            .unwrap()
            .len(),
            3
        );
        let done = TaskFilter {
            status: Some("Concluída".into()),
            ..Default::default()
        };
        assert_eq!(list(&c, &done).unwrap()[0].id, b.id);
        assert!(set_status(&c, b.id, "Feita").is_err());
    }

    #[test]
    fn filters_and_delete() {
        let db = setup();
        let c = db.conn().unwrap();
        create(
            &c,
            TaskInput {
                case_id: Some(10),
                priority: "Urgente".into(),
                ..t("Prazo fatal")
            },
        )
        .unwrap();
        let x = create(
            &c,
            TaskInput {
                client_id: Some(2),
                ..t("Ligar")
            },
        )
        .unwrap();
        assert_eq!(
            list(
                &c,
                &TaskFilter {
                    client_id: Some(1),
                    ..Default::default()
                }
            )
            .unwrap()
            .len(),
            1
        );
        assert_eq!(
            list(
                &c,
                &TaskFilter {
                    priority: Some("Urgente".into()),
                    ..Default::default()
                }
            )
            .unwrap()
            .len(),
            1
        );
        assert_eq!(
            list(
                &c,
                &TaskFilter {
                    query: Some("bruno".into()),
                    ..Default::default()
                }
            )
            .unwrap()[0]
                .id,
            x.id
        );
        delete(&c, x.id).unwrap();
        assert!(matches!(get(&c, x.id), Err(AppError::NotFound)));
        // excluir o processo mantém a tarefa, sem vínculo
        c.execute("DELETE FROM cases WHERE id = 10", []).unwrap();
        assert_eq!(list(&c, &TaskFilter::default()).unwrap()[0].case_id, None);
    }
}
