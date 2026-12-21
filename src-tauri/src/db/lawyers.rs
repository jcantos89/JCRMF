//! Repositório de advogados (cadastrados em Configurações) e sua qualificação.

use rusqlite::{params, Connection, Row};
use serde::{Deserialize, Serialize};

use crate::domain::address;
use crate::domain::qualification::{self, LawyerParty, Qualification};
use crate::error::{AppError, AppResult};

#[derive(Debug, Serialize, Clone)]
pub struct Lawyer {
    pub id: i64,
    pub name: String,
    pub oab: Option<String>,
    pub oab_uf: Option<String>,
    pub sex: Option<String>,
    pub marital_status: Option<String>,
    pub office_address: Option<String>,
    pub email: Option<String>,
    pub active: bool,
    /// processos em que é o responsável (para avisar antes de desativar)
    pub cases: i64,
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct LawyerInput {
    pub name: String,
    pub oab: Option<String>,
    pub oab_uf: Option<String>,
    pub sex: Option<String>,
    pub marital_status: Option<String>,
    pub office_address: Option<String>,
    pub email: Option<String>,
}

const COLS: &str =
    "l.id, l.name, l.oab, l.oab_uf, l.sex, l.marital_status, l.office_address, l.email, l.active,
     (SELECT COUNT(*) FROM cases c WHERE c.lawyer_id = l.id)";

fn map(r: &Row<'_>) -> rusqlite::Result<Lawyer> {
    Ok(Lawyer {
        id: r.get(0)?,
        name: r.get(1)?,
        oab: r.get(2)?,
        oab_uf: r.get(3)?,
        sex: r.get(4)?,
        marital_status: r.get(5)?,
        office_address: r.get(6)?,
        email: r.get(7)?,
        active: r.get(8)?,
        cases: r.get(9)?,
    })
}

pub fn list(conn: &Connection, only_active: bool) -> AppResult<Vec<Lawyer>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLS} FROM lawyers l WHERE (?1 = 0 OR l.active = 1) ORDER BY l.active DESC, l.name COLLATE NOCASE"
    ))?;
    let rows = stmt.query_map([only_active], map)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn get(conn: &Connection, id: i64) -> AppResult<Lawyer> {
    Ok(conn.query_row(
        &format!("SELECT {COLS} FROM lawyers l WHERE l.id = ?1"),
        [id],
        map,
    )?)
}

fn required(v: Option<String>, msg: &str) -> AppResult<String> {
    v.map(|s| s.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::validation(msg))
}

/// Todos os campos são obrigatórios: são os que entram na qualificação.
pub fn validate(input: LawyerInput) -> AppResult<LawyerInput> {
    let name = required(Some(input.name), "Informe o nome completo do advogado.")?;
    if name.chars().count() < 5 || !name.contains(' ') {
        return Err(AppError::validation(
            "Informe o nome completo (nome e sobrenome).",
        ));
    }
    if name.chars().count() > 150 {
        return Err(AppError::validation(
            "Nome muito longo (máx. 150 caracteres).",
        ));
    }
    let oab = required(input.oab, "Informe o número da OAB.")?.to_uppercase();
    if oab.chars().count() > 20 || !oab.chars().any(|c| c.is_ascii_digit()) {
        return Err(AppError::validation("Número da OAB inválido."));
    }
    let oab_uf = required(input.oab_uf, "Informe a UF da OAB.")?.to_uppercase();
    if !address::is_valid_uf(&oab_uf) {
        return Err(AppError::validation("UF da OAB inválida."));
    }
    let sex = required(input.sex, "Informe o sexo (usado na qualificação).")?.to_uppercase();
    if sex != "M" && sex != "F" {
        return Err(AppError::validation("Sexo inválido."));
    }
    let marital_status = required(input.marital_status, "Informe o estado civil.")?;
    if !qualification::is_marital_key(&marital_status) {
        return Err(AppError::validation("Estado civil inválido."));
    }
    let office_address = required(input.office_address, "Informe o endereço do escritório.")?;
    if office_address.chars().count() > 300 {
        return Err(AppError::validation(
            "Endereço muito longo (máx. 300 caracteres).",
        ));
    }
    let email = required(input.email, "Informe o e-mail do advogado.")?.to_lowercase();
    if !address::is_plausible_email(&email) {
        return Err(AppError::validation("E-mail inválido."));
    }
    Ok(LawyerInput {
        name,
        oab: Some(oab),
        oab_uf: Some(oab_uf),
        sex: Some(sex),
        marital_status: Some(marital_status),
        office_address: Some(office_address),
        email: Some(email),
    })
}

fn ensure_unique_oab(conn: &Connection, l: &LawyerInput, except: i64) -> AppResult<()> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM lawyers WHERE oab = ?1 AND oab_uf = ?2 AND id <> ?3",
        params![l.oab, l.oab_uf, except],
        |r| r.get(0),
    )?;
    if n > 0 {
        return Err(AppError::validation("Já existe um advogado com esta OAB."));
    }
    Ok(())
}

pub fn create(conn: &Connection, input: LawyerInput) -> AppResult<Lawyer> {
    let l = validate(input)?;
    ensure_unique_oab(conn, &l, -1)?;
    conn.execute(
        "INSERT INTO lawyers (name, oab, oab_uf, sex, marital_status, office_address, email)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            l.name,
            l.oab,
            l.oab_uf,
            l.sex,
            l.marital_status,
            l.office_address,
            l.email
        ],
    )?;
    get(conn, conn.last_insert_rowid())
}

pub fn update(conn: &Connection, id: i64, input: LawyerInput) -> AppResult<Lawyer> {
    let l = validate(input)?;
    ensure_unique_oab(conn, &l, id)?;
    let n = conn.execute(
        "UPDATE lawyers SET name=?1, oab=?2, oab_uf=?3, sex=?4, marital_status=?5, office_address=?6, email=?7
         WHERE id=?8",
        params![l.name, l.oab, l.oab_uf, l.sex, l.marital_status, l.office_address, l.email, id],
    )?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    get(conn, id)
}

/// Desativar tira o advogado das listas de escolha; os processos continuam com ele.
pub fn set_active(conn: &Connection, id: i64, active: bool) -> AppResult<Lawyer> {
    let n = conn.execute(
        "UPDATE lawyers SET active = ?1 WHERE id = ?2",
        params![active, id],
    )?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    get(conn, id)
}

/// Exclui só quem não está vinculado a processos nem tarefas; do contrário, desative.
pub fn delete(conn: &Connection, id: i64) -> AppResult<()> {
    let linked: i64 = conn.query_row(
        "SELECT (SELECT COUNT(*) FROM cases WHERE lawyer_id = ?1) + (SELECT COUNT(*) FROM tasks WHERE assigned_to = ?1)",
        [id],
        |r| r.get(0),
    )?;
    if linked > 0 {
        return Err(AppError::validation(
            "Este advogado está vinculado a processos ou tarefas. Desative-o em vez de excluir.",
        ));
    }
    if conn.execute("DELETE FROM lawyers WHERE id = ?1", [id])? == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

pub fn qualification(conn: &Connection, id: i64) -> AppResult<Qualification> {
    let l = get(conn, id)?;
    Ok(qualification::lawyer(&LawyerParty {
        name: &l.name,
        sex: l.sex.as_deref(),
        marital_status: l.marital_status.as_deref(),
        oab: l.oab.as_deref(),
        oab_uf: l.oab_uf.as_deref(),
        office_address: l.office_address.as_deref(),
        email: l.email.as_deref(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    pub(crate) fn helena() -> LawyerInput {
        LawyerInput {
            name: "  Helena   Duarte Carvalho ".into(),
            oab: Some("245.118".into()),
            oab_uf: Some("sp".into()),
            sex: Some("f".into()),
            marital_status: Some("casado".into()),
            office_address: Some("Rua Boa Vista, 254, Centro, São Paulo/SP".into()),
            email: Some("Helena@Exemplo.adv.br".into()),
        }
    }

    #[test]
    fn crud_and_qualification() {
        let db = Db::open_in_memory().unwrap();
        let c = db.conn().unwrap();
        let l = create(&c, helena()).unwrap();
        assert_eq!(l.name, "Helena Duarte Carvalho");
        assert_eq!(l.oab_uf.as_deref(), Some("SP"));
        assert_eq!(l.email.as_deref(), Some("helena@exemplo.adv.br"));
        let q = qualification(&c, l.id).unwrap();
        assert!(q.text.starts_with(
            "Helena Duarte Carvalho, brasileira, casada, inscrita na OAB n.º 245.118/SP"
        ));
        assert!(q.missing.is_empty());

        // OAB duplicada
        assert!(create(&c, helena()).is_err());
        // desativar some da lista de ativos
        set_active(&c, l.id, false).unwrap();
        assert!(list(&c, true).unwrap().is_empty());
        assert_eq!(list(&c, false).unwrap().len(), 1);
        delete(&c, l.id).unwrap();
    }

    #[test]
    fn required_fields() {
        for (field, msg) in [
            ("oab", "OAB"),
            ("oab_uf", "UF"),
            ("sex", "sexo"),
            ("marital_status", "estado civil"),
            ("office_address", "endereço"),
            ("email", "e-mail"),
        ] {
            let mut i = helena();
            match field {
                "oab" => i.oab = None,
                "oab_uf" => i.oab_uf = Some(" ".into()),
                "sex" => i.sex = None,
                "marital_status" => i.marital_status = None,
                "office_address" => i.office_address = None,
                _ => i.email = None,
            }
            let err = validate(i).unwrap_err().to_string();
            assert!(err.contains(msg), "{field}: {err}");
        }
        let mut i = helena();
        i.name = "Helena".into();
        assert!(validate(i).is_err(), "nome completo exige sobrenome");
    }
}
