//! Erros da aplicação. Tudo que cruza a fronteira Tauri vira `{ code, message }`
//! com mensagem amigável em pt-BR. Detalhes técnicos só vão para o log
//! (sem PII — nunca logamos valores de campos do usuário).

use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    Validation(String),

    #[error("Registro não encontrado.")]
    NotFound,

    #[error("Já existe um registro com esses dados.")]
    Conflict,

    #[error("Este registro está em uso e não pode ser removido.")]
    InUse,

    #[error("Erro ao acessar o banco de dados. Tente novamente.")]
    Db(#[source] rusqlite::Error),

    #[error("Erro ao atualizar a estrutura do banco de dados.")]
    Migration(#[from] rusqlite_migration::Error),

    #[error("Erro de leitura/gravação de arquivo.")]
    Io(#[from] std::io::Error),

    #[error("Não foi possível localizar a pasta de dados do sistema.")]
    NoDataDir,

    #[error("Erro interno. Consulte o log para detalhes.")]
    Internal(String),
}

impl AppError {
    pub fn validation(msg: impl Into<String>) -> Self {
        Self::Validation(msg.into())
    }

    pub fn code(&self) -> &'static str {
        match self {
            Self::Validation(_) => "validation",
            Self::NotFound => "not_found",
            Self::Conflict => "conflict",
            Self::InUse => "in_use",
            Self::Db(_) => "db",
            Self::Migration(_) => "migration",
            Self::Io(_) => "io",
            Self::NoDataDir => "no_data_dir",
            Self::Internal(_) => "internal",
        }
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(e: rusqlite::Error) -> Self {
        use rusqlite::ErrorCode;
        match &e {
            rusqlite::Error::QueryReturnedNoRows => Self::NotFound,
            rusqlite::Error::SqliteFailure(f, _) if f.code == ErrorCode::ConstraintViolation => {
                // 1555/2067 = UNIQUE/PK; 787 = FOREIGN KEY
                match f.extended_code {
                    1555 | 2067 => Self::Conflict,
                    787 => Self::InUse,
                    _ => Self::Validation("Dados inválidos para este registro.".into()),
                }
            }
            _ => Self::Db(e),
        }
    }
}

#[derive(Serialize)]
struct Wire<'a> {
    code: &'a str,
    message: String,
}

impl AppError {
    /// Mensagem mostrada ao usuário; detalha alguns erros de arquivo comuns.
    fn user_message(&self) -> String {
        if let Self::Io(e) = self {
            match e.kind() {
                std::io::ErrorKind::NotFound => return "Arquivo ou pasta não encontrado.".into(),
                std::io::ErrorKind::PermissionDenied => {
                    return "Sem permissão para acessar o arquivo ou a pasta.".into()
                }
                _ => {}
            }
        }
        self.to_string()
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        // Erros internos são logados aqui, uma única vez, na fronteira.
        match self {
            Self::Validation(_) | Self::NotFound | Self::Conflict | Self::InUse => {}
            other => tracing::error!(code = other.code(), error = ?other, "erro no comando"),
        }
        Wire {
            code: self.code(),
            message: self.user_message(),
        }
        .serialize(s)
    }
}

pub type AppResult<T> = Result<T, AppError>;
