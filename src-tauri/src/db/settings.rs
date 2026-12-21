//! Repositório de configurações (chave/valor).

use std::collections::BTreeMap;

use rusqlite::{params, Connection};

use crate::error::{AppError, AppResult};

/// Chaves aceitas — impede que o frontend grave lixo arbitrário.
/// O logo (`firm_logo`) tem comando próprio, com validação da imagem.
/// `default_oab` não é mais usada (0.1.0), mas segue aceita para não quebrar dados antigos.
pub const ALLOWED_KEYS: &[&str] = &["firm_name", "accent_color", "default_oab", "close_to_tray"];

/// Chaves internas, gravadas só pelo próprio núcleo.
pub const TRAY_HINT_KEY: &str = "tray_hint_shown";

pub const LOGO_KEY: &str = "firm_logo";
/// Tamanho máximo da imagem decodificada.
pub const LOGO_MAX_BYTES: usize = 512 * 1024;

pub fn get_all(conn: &Connection) -> AppResult<BTreeMap<String, String>> {
    let mut stmt = conn.prepare("SELECT key, value FROM settings")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn set(conn: &Connection, key: &str, value: &str) -> AppResult<()> {
    if !ALLOWED_KEYS.contains(&key) {
        return Err(AppError::validation("Configuração desconhecida."));
    }
    if key == "accent_color" && !is_hex_color(value) {
        return Err(AppError::validation("Cor inválida. Use o formato #RRGGBB."));
    }
    if key == "close_to_tray" && !matches!(value, "0" | "1") {
        return Err(AppError::validation("Valor inválido."));
    }
    if key == "firm_name" && value.trim().is_empty() {
        return Err(AppError::validation("Informe o nome do escritório."));
    }
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value.trim()],
    )?;
    Ok(())
}

pub fn get(conn: &Connection, key: &str) -> AppResult<Option<String>> {
    use rusqlite::OptionalExtension;
    Ok(conn
        .query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| {
            r.get(0)
        })
        .optional()?)
}

/// Grava uma chave interna (sem passar pela lista do frontend).
pub fn set_internal(conn: &Connection, key: &str, value: &str) -> AppResult<()> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(())
}

/// Fechar a janela mantém o app na bandeja? (padrão: sim)
pub fn close_to_tray(conn: &Connection) -> AppResult<bool> {
    Ok(get(conn, "close_to_tray")?.as_deref() != Some("0"))
}

/// Grava o logo como data URL (PNG, JPEG ou WebP), conferindo o conteúdo real da imagem.
pub fn set_logo(conn: &Connection, data_url: &str) -> AppResult<()> {
    use base64::Engine;
    let bad = || AppError::validation("Imagem inválida. Use PNG, JPEG ou WebP.");
    let (header, b64) = data_url.trim().split_once(',').ok_or_else(bad)?;
    let mime = header
        .strip_prefix("data:")
        .and_then(|h| h.strip_suffix(";base64"))
        .ok_or_else(bad)?;
    if b64.len() > LOGO_MAX_BYTES * 4 / 3 + 4 {
        return Err(AppError::validation("Imagem muito grande (máx. 512 KB)."));
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(b64)
        .map_err(|_| bad())?;
    if bytes.len() > LOGO_MAX_BYTES {
        return Err(AppError::validation("Imagem muito grande (máx. 512 KB)."));
    }
    let magic_ok = match mime {
        "image/png" => bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
        "image/jpeg" => bytes.starts_with(&[0xFF, 0xD8, 0xFF]),
        "image/webp" => bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP",
        _ => false,
    };
    if !magic_ok {
        return Err(bad());
    }
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![LOGO_KEY, format!("data:{mime};base64,{b64}")],
    )?;
    Ok(())
}

/// Registra a data/hora do último backup exportado (exibida em Configurações).
pub fn last_backup(conn: &Connection) -> AppResult<Option<String>> {
    use rusqlite::OptionalExtension;
    Ok(conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'last_backup_at'",
            [],
            |r| r.get(0),
        )
        .optional()?)
}

pub fn record_backup(conn: &Connection, when: &str) -> AppResult<()> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('last_backup_at', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [when],
    )?;
    Ok(())
}

pub fn clear_logo(conn: &Connection) -> AppResult<()> {
    conn.execute("DELETE FROM settings WHERE key = ?1", [LOGO_KEY])?;
    Ok(())
}

fn is_hex_color(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    #[test]
    fn roundtrip_and_validation() {
        let db = Db::open_in_memory().unwrap();
        let c = db.conn().unwrap();
        set(&c, "firm_name", "Silva & Souza Advogados").unwrap();
        assert_eq!(get_all(&c).unwrap()["firm_name"], "Silva & Souza Advogados");
        assert!(set(&c, "accent_color", "azul").is_err());
        assert!(set(&c, "hacker", "x").is_err());
        assert!(set(&c, "firm_name", "   ").is_err());
        assert!(
            set(&c, "firm_logo", "data:image/png;base64,AAAA").is_err(),
            "logo só pelo comando próprio"
        );
    }

    #[test]
    fn logo_validation() {
        use base64::Engine;
        let db = Db::open_in_memory().unwrap();
        let c = db.conn().unwrap();
        let b64 = |b: &[u8]| base64::engine::general_purpose::STANDARD.encode(b);
        let png = [b"\x89PNG\r\n\x1a\n".as_slice(), &[0u8; 16]].concat();
        set_logo(&c, &format!("data:image/png;base64,{}", b64(&png))).unwrap();
        assert!(get_all(&c).unwrap()[LOGO_KEY].starts_with("data:image/png;base64,"));

        // tipo declarado não bate com o conteúdo
        assert!(set_logo(&c, &format!("data:image/jpeg;base64,{}", b64(&png))).is_err());
        // SVG não é aceito (pode carregar script)
        assert!(set_logo(&c, &format!("data:image/svg+xml;base64,{}", b64(b"<svg/>"))).is_err());
        assert!(set_logo(&c, "data:image/png;base64,@@@").is_err());
        assert!(set_logo(&c, "https://exemplo.com/logo.png").is_err());
        let big = [png.clone(), vec![0u8; LOGO_MAX_BYTES]].concat();
        assert!(
            set_logo(&c, &format!("data:image/png;base64,{}", b64(&big)))
                .unwrap_err()
                .to_string()
                .contains("grande")
        );

        clear_logo(&c).unwrap();
        assert!(!get_all(&c).unwrap().contains_key(LOGO_KEY));
    }
}
