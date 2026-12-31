//! Visão geral do Dashboard: uma única consulta agregada para a tela inicial.
//! `today` vem de fora (ISO) para manter tudo testável.

use chrono::{Datelike, Duration, NaiveDate};
use rusqlite::{params, Connection};
use serde::Serialize;

use crate::db::finance::{self, map_tx, Summary, Transaction, TX_SELECT};
use crate::db::tasks::{self, Task, TaskFilter};
use crate::domain::legal;
use crate::error::{AppError, AppResult};

/// Janela de "próximos dias" para tarefas e vencimentos.
pub const HORIZON_DAYS: i64 = 7;
/// Meses no gráfico de receitas × despesas (inclui o mês atual).
pub const CHART_MONTHS: u32 = 12;

#[derive(Debug, Serialize, Default, PartialEq, Eq)]
pub struct Counts {
    pub active_clients: i64,
    pub active_cases: i64,
    pub open_tasks: i64,
    pub overdue_tasks: i64,
    pub today_tasks: i64,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct RecentEvent {
    pub id: i64,
    pub case_id: i64,
    pub case_number: Option<String>,
    pub client_name: String,
    pub date: String,
    pub kind: String,
    pub description: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct MonthPoint {
    /// "AAAA-MM"
    pub month: String,
    /// Recebido no mês.
    pub income: i64,
    /// Pago no mês.
    pub expense: i64,
}

#[derive(Debug, Serialize)]
pub struct Overview {
    pub today: String,
    pub counts: Counts,
    /// Saldo atual somado das contas ativas.
    pub cash: i64,
    /// Resumo do mês corrente.
    pub month: Summary,
    /// Total previsto a receber já vencido (qualquer data anterior a hoje).
    pub overdue_receivable: i64,
    /// Total previsto a pagar já vencido.
    pub overdue_payable: i64,
    /// Tarefas abertas atrasadas ou com prazo nos próximos dias.
    pub agenda: Vec<Task>,
    /// Lançamentos previstos vencidos ou que vencem nos próximos dias.
    pub due: Vec<Transaction>,
    pub recent_events: Vec<RecentEvent>,
    pub monthly: Vec<MonthPoint>,
    /// Aniversariantes de hoje e dos próximos 7 dias.
    pub birthdays: Vec<super::messages::Birthday>,
}

fn ymd(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

/// Primeiro dia de `n` meses antes do mês de `d`.
fn months_back(d: NaiveDate, n: u32) -> Option<NaiveDate> {
    let idx = d.year() * 12 + d.month0() as i32 - n as i32;
    NaiveDate::from_ymd_opt(idx.div_euclid(12), idx.rem_euclid(12) as u32 + 1, 1)
}

pub fn overview(conn: &Connection, today: &str) -> AppResult<Overview> {
    let t = legal::parse_iso_date(today)
        .ok_or_else(|| AppError::Internal("data de hoje inválida".into()))?;
    let horizon = ymd(t + Duration::days(HORIZON_DAYS));

    let counts = conn.query_row(
        "SELECT
            (SELECT COUNT(*) FROM clients WHERE archived = 0),
            (SELECT COUNT(*) FROM cases WHERE status NOT IN ('Encerrado', 'Arquivado')),
            (SELECT COUNT(*) FROM tasks WHERE status <> 'Concluída'),
            (SELECT COUNT(*) FROM tasks WHERE status <> 'Concluída' AND due_date < ?1),
            (SELECT COUNT(*) FROM tasks WHERE status <> 'Concluída' AND due_date = ?1)",
        [today],
        |r| {
            Ok(Counts {
                active_clients: r.get(0)?,
                active_cases: r.get(1)?,
                open_tasks: r.get(2)?,
                overdue_tasks: r.get(3)?,
                today_tasks: r.get(4)?,
            })
        },
    )?;

    let cash = finance::list_accounts(conn, false)?
        .iter()
        .map(|a| a.balance.current)
        .sum();
    let month = finance::month_summary(conn, t.year(), t.month(), today)?;

    let (overdue_receivable, overdue_payable): (i64, i64) = conn.query_row(
        "SELECT
            COALESCE(SUM(CASE WHEN direction = 'in'  THEN amount_cents END), 0),
            COALESCE(SUM(CASE WHEN direction = 'out' THEN amount_cents END), 0)
         FROM transactions WHERE status = 'Previsto' AND date < ?1",
        [today],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;

    // Agenda: reaproveita a listagem de tarefas (mesmos joins/nomes), filtrando pela janela.
    let mut agenda: Vec<Task> = tasks::list(conn, &TaskFilter::default())?
        .into_iter()
        .filter(|k| k.due_date.as_deref().is_some_and(|d| d <= horizon.as_str()))
        .collect();
    agenda.sort_by(|a, b| a.due_date.cmp(&b.due_date).then(a.id.cmp(&b.id)));
    agenda.truncate(10);

    let mut stmt = conn.prepare(&format!(
        "{TX_SELECT} WHERE t.status = 'Previsto' AND t.date <= ?1 ORDER BY t.date, t.id LIMIT 8"
    ))?;
    let due = stmt
        .query_map([&horizon], map_tx)?
        .collect::<Result<Vec<_>, _>>()?;

    let mut stmt = conn.prepare(
        "SELECT e.id, e.case_id, k.number, c.name, e.date, e.kind, e.description
         FROM case_events e JOIN cases k ON k.id = e.case_id JOIN clients c ON c.id = k.client_id
         WHERE e.date <= ?1
         ORDER BY e.date DESC, e.id DESC LIMIT 6",
    )?;
    let recent_events = stmt
        .query_map([today], |r| {
            Ok(RecentEvent {
                id: r.get(0)?,
                case_id: r.get(1)?,
                case_number: r.get(2)?,
                client_name: r.get(3)?,
                date: r.get(4)?,
                kind: r.get(5)?,
                description: r.get(6)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let first = months_back(t, CHART_MONTHS - 1)
        .ok_or_else(|| AppError::Internal("intervalo do gráfico".into()))?;
    let last_day = months_back(t, 0)
        .and_then(|m| m.checked_add_months(chrono::Months::new(1)))
        .map(|d| d - Duration::days(1))
        .ok_or_else(|| AppError::Internal("intervalo do gráfico".into()))?;
    let mut stmt = conn.prepare(
        "SELECT substr(date, 1, 7),
                COALESCE(SUM(CASE WHEN direction = 'in'  THEN amount_cents END), 0),
                COALESCE(SUM(CASE WHEN direction = 'out' THEN amount_cents END), 0)
         FROM transactions
         WHERE status <> 'Previsto' AND date BETWEEN ?1 AND ?2
         GROUP BY 1",
    )?;
    let rows = stmt
        .query_map(params![ymd(first), ymd(last_day)], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let monthly = (0..CHART_MONTHS)
        .rev()
        .filter_map(|n| months_back(t, n))
        .map(|m| {
            let key = m.format("%Y-%m").to_string();
            let (income, expense) = rows
                .iter()
                .find(|(k, _, _)| *k == key)
                .map(|(_, i, e)| (*i, *e))
                .unwrap_or((0, 0));
            MonthPoint {
                month: key,
                income,
                expense,
            }
        })
        .collect();

    Ok(Overview {
        today: today.to_string(),
        counts,
        cash,
        month,
        overdue_receivable,
        overdue_payable,
        agenda,
        due,
        recent_events,
        monthly,
        birthdays: super::messages::upcoming(conn, t, 7)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    const TODAY: &str = "2026-12-21";

    fn setup() -> Db {
        let db = Db::open_in_memory().unwrap();
        db.conn()
            .unwrap()
            .execute_batch(
                "INSERT INTO clients (id, kind, name) VALUES (1, 'PF', 'Ana'), (2, 'PJ', 'Beta Ltda');
                 INSERT INTO clients (id, kind, name, archived) VALUES (3, 'PF', 'Antigo', 1);
                 INSERT INTO cases (id, client_id, area, number, status) VALUES
                    (10, 1, 'Cível', '00000011120248260100', 'Ativo'),
                    (11, 2, 'Trabalhista', NULL, 'Encerrado');
                 INSERT INTO case_events (case_id, date, kind, description) VALUES
                    (10, '2026-12-01', 'Despacho', 'Cite-se'),
                    (10, '2026-12-20', 'Audiência', 'Audiência designada'),
                    (11, '2027-01-10', 'Outro', 'futuro não aparece');
                 INSERT INTO tasks (title, due_date, status) VALUES
                    ('atrasada', '2026-12-18', 'Pendente'),
                    ('hoje', '2026-12-21', 'Em andamento'),
                    ('semana', '2026-12-28', 'Pendente'),
                    ('depois', '2026-12-29', 'Pendente'),
                    ('sem prazo', NULL, 'Pendente'),
                    ('feita', '2026-12-10', 'Concluída');
                 INSERT INTO transactions (account_id, direction, amount_cents, category, date, status) VALUES
                    (1, 'in',  100000, 'Honorários', '2026-12-05', 'Recebido'),
                    (1, 'out',  30000, 'Aluguel',    '2026-12-06', 'Pago'),
                    (1, 'in',   50000, 'Honorários', '2026-11-10', 'Previsto'),
                    (1, 'out',   9000, 'Impostos',   '2026-12-27', 'Previsto'),
                    (1, 'out',   7000, 'Impostos',   '2027-02-01', 'Previsto'),
                    (1, 'in',   20000, 'Honorários', '2026-01-15', 'Recebido'),
                    (1, 'in',   99999, 'Honorários', '2025-12-15', 'Recebido');",
            )
            .unwrap();
        db
    }

    #[test]
    fn overview_aggregates_everything() {
        let db = setup();
        let o = overview(&db.conn().unwrap(), TODAY).unwrap();
        assert_eq!(
            o.counts,
            Counts {
                active_clients: 2,
                active_cases: 1,
                open_tasks: 5,
                overdue_tasks: 1,
                today_tasks: 1
            }
        );
        assert_eq!(o.cash, 100000 - 30000 + 20000 + 99999);
        assert_eq!(
            (o.month.income, o.month.expense, o.month.balance),
            (100000, 30000, 70000)
        );
        assert_eq!((o.overdue_receivable, o.overdue_payable), (50000, 0));

        let titles: Vec<_> = o.agenda.iter().map(|t| t.title.as_str()).collect();
        assert_eq!(titles, ["atrasada", "hoje", "semana"]);

        let due: Vec<_> = o.due.iter().map(|t| t.date.as_str()).collect();
        assert_eq!(
            due,
            ["2026-11-10", "2026-12-27"],
            "vencidos + próximos 7 dias, em ordem"
        );

        assert_eq!(o.recent_events.len(), 2);
        assert_eq!(o.recent_events[0].description, "Audiência designada");
        assert_eq!(o.recent_events[0].client_name, "Ana");
    }

    #[test]
    fn chart_covers_twelve_months_with_zeros() {
        let db = setup();
        let o = overview(&db.conn().unwrap(), TODAY).unwrap();
        assert_eq!(o.monthly.len(), 12);
        assert_eq!(o.monthly[0].month, "2026-01");
        assert_eq!(o.monthly[0].income, 20000, "dez/2025 fica de fora");
        assert_eq!(
            o.monthly[11],
            MonthPoint {
                month: "2026-12".into(),
                income: 100000,
                expense: 30000
            }
        );
        assert_eq!(o.monthly[10].income, 0, "previsto não entra no gráfico");
    }

    #[test]
    fn months_back_crosses_years() {
        let d = NaiveDate::from_ymd_opt(2026, 3, 31).unwrap();
        assert_eq!(months_back(d, 0), NaiveDate::from_ymd_opt(2026, 3, 1));
        assert_eq!(months_back(d, 3), NaiveDate::from_ymd_opt(2025, 12, 1));
        assert_eq!(months_back(d, 14), NaiveDate::from_ymd_opt(2025, 1, 1));
    }

    #[test]
    fn empty_database_is_fine() {
        let db = Db::open_in_memory().unwrap();
        let o = overview(&db.conn().unwrap(), TODAY).unwrap();
        assert_eq!(o.counts, Counts::default());
        assert!(o.agenda.is_empty() && o.due.is_empty() && o.recent_events.is_empty());
        assert!(o.monthly.iter().all(|m| m.income == 0 && m.expense == 0));
    }
}
