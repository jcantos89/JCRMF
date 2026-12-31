//! Aniversariantes e mensagens de WhatsApp (cobrança e parabéns) a partir do cadastro.

use chrono::NaiveDate;
use rusqlite::{params, Connection};
use serde::Serialize;

use super::{clients, finance, settings};
use crate::domain::legal::parse_iso_date;
use crate::domain::whatsapp::{self, Charge};
use crate::error::{AppError, AppResult};

#[derive(Debug, Serialize, Clone, PartialEq, Eq)]
pub struct Birthday {
    pub client_id: i64,
    pub name: String,
    pub phone: Option<String>,
    pub birth_date: String,
    /// Data do aniversário (próxima ocorrência), 'AAAA-MM-DD'.
    pub date: String,
    /// Idade que completa.
    pub age: i32,
    /// 0 = hoje.
    pub days_left: i64,
}

/// Clientes ativos que fazem aniversário de hoje até `days` dias à frente, do mais próximo.
pub fn upcoming(conn: &Connection, today: NaiveDate, days: i64) -> AppResult<Vec<Birthday>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, phone, birth_date FROM clients
         WHERE kind = 'PF' AND archived = 0 AND birth_date IS NOT NULL",
    )?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, String>(3)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut out: Vec<Birthday> = rows
        .into_iter()
        .filter_map(|(id, name, phone, birth)| {
            let b = parse_iso_date(&birth)?;
            let (date, age) = whatsapp::next_birthday(b, today)?;
            let days_left = (date - today).num_days();
            (days_left <= days).then(|| Birthday {
                client_id: id,
                name,
                phone,
                birth_date: birth,
                date: date.format("%Y-%m-%d").to_string(),
                age,
                days_left,
            })
        })
        .collect();
    out.sort_by(|a, b| a.days_left.cmp(&b.days_left).then(a.name.cmp(&b.name)));
    Ok(out)
}

/// Aniversariantes de hoje ainda não avisados neste ano; marca-os como avisados.
pub fn take_today(conn: &Connection, today: NaiveDate) -> AppResult<Vec<Birthday>> {
    use chrono::Datelike;
    let year = today.year();
    let mut due = Vec::new();
    for b in upcoming(conn, today, 0)? {
        let n = conn.execute(
            "UPDATE clients SET birthday_notified_year = ?1
             WHERE id = ?2 AND (birthday_notified_year IS NULL OR birthday_notified_year < ?1)",
            params![year, b.client_id],
        )?;
        if n > 0 {
            due.push(b);
        }
    }
    Ok(due)
}

fn firm(conn: &Connection) -> AppResult<String> {
    Ok(settings::get(conn, "firm_name")?.unwrap_or_default())
}

fn phone_of(c: &clients::Client) -> AppResult<String> {
    let phone = c.phone.as_deref().unwrap_or("");
    if phone.trim().is_empty() {
        return Err(AppError::validation(
            "Este cliente não tem telefone cadastrado. Inclua o WhatsApp no cadastro.",
        ));
    }
    whatsapp::international(phone).ok_or_else(|| {
        AppError::validation("O telefone do cliente não parece válido para o WhatsApp.")
    })
}

/// Link do WhatsApp com a cobrança de um recebível em aberto.
pub fn charge_link(conn: &Connection, transaction_id: i64, today: NaiveDate) -> AppResult<String> {
    let t = finance::get_transaction(conn, transaction_id)?;
    if t.direction != "in" || t.status != "Previsto" {
        return Err(AppError::validation(
            "Só é possível cobrar uma receita ainda não recebida.",
        ));
    }
    let client_id = t
        .client_id
        .ok_or_else(|| AppError::validation("Este lançamento não está ligado a um cliente."))?;
    let c = clients::get(conn, client_id)?;
    let phone = phone_of(&c)?;
    let due =
        parse_iso_date(&t.date).ok_or_else(|| AppError::Internal("data do lançamento".into()))?;
    let pj = c.kind == "PJ";
    let text = whatsapp::charge_message(
        &Charge {
            person: if pj {
                c.rep_name.as_deref()
            } else {
                Some(c.name.as_str())
            },
            company: pj.then_some(c.name.as_str()),
            firm: &firm(conn)?,
            amount_cents: t.amount_cents,
            due,
            description: t.description.as_deref(),
            installment: t.installment_no.zip(t.installments),
        },
        today,
    );
    Ok(whatsapp::link(&phone, &text))
}

/// Link do WhatsApp com a mensagem de feliz aniversário.
pub fn birthday_link(conn: &Connection, client_id: i64) -> AppResult<String> {
    let c = clients::get(conn, client_id)?;
    let phone = phone_of(&c)?;
    Ok(whatsapp::link(
        &phone,
        &whatsapp::birthday_message(&c.name, &firm(conn)?),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    fn setup() -> Db {
        let db = Db::open_in_memory().unwrap();
        {
            let c = db.conn().unwrap();
            c.execute_batch(
                "INSERT INTO clients (id, kind, name, phone, birth_date) VALUES
                    (1, 'PF', 'Ana Souza', '11987654321', '1990-12-30'),
                    (2, 'PF', 'Bruno Lima', NULL, '1985-01-03'),
                    (3, 'PF', 'Carla Dias', '11911112222', '1970-02-10'),
                    (4, 'PJ', 'Acme Ltda', '1133334444', NULL);
                 UPDATE clients SET rep_name = 'JOSÉ ROCHA' WHERE id = 4;
                 INSERT OR IGNORE INTO accounts (id, name, kind) VALUES (1, 'Conta teste', 'cash');
                 INSERT INTO transactions (id, account_id, direction, amount_cents, category, date, client_id, status)
                 VALUES (10, 1, 'in', 50000, 'Honorários', '2026-12-20', 4, 'Previsto'),
                        (11, 1, 'in', 50000, 'Honorários', '2026-12-20', 1, 'Recebido');",
            )
            .unwrap();
        }
        db
    }

    #[test]
    fn upcoming_and_notified_once() {
        let db = setup();
        let c = db.conn().unwrap();
        let today = d("2026-12-30");
        let list = upcoming(&c, today, 7).unwrap();
        let names: Vec<_> = list
            .iter()
            .map(|b| (b.name.as_str(), b.days_left, b.age))
            .collect();
        assert_eq!(names, vec![("Ana Souza", 0, 36), ("Bruno Lima", 4, 42)]);

        assert_eq!(take_today(&c, today).unwrap().len(), 1);
        assert!(
            take_today(&c, today).unwrap().is_empty(),
            "só uma vez por ano"
        );
        assert_eq!(take_today(&c, d("2027-12-30")).unwrap().len(), 1);
    }

    #[test]
    fn links() {
        let db = setup();
        let c = db.conn().unwrap();
        let l = charge_link(&c, 10, d("2026-12-30")).unwrap();
        assert!(
            l.starts_with("https://wa.me/551133334444?text=Ol%C3%A1%2C%20Jos%C3%A9%21"),
            "{l}"
        );
        assert!(charge_link(&c, 11, d("2026-12-30")).is_err(), "já recebido");
        assert!(birthday_link(&c, 2).is_err(), "sem telefone");
        assert!(birthday_link(&c, 1)
            .unwrap()
            .contains("Feliz%20anivers%C3%A1rio"));
    }
}
