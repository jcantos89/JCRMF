-- LawCRM — esquema inicial
-- Convenções:
--   * dinheiro sempre em centavos (INTEGER)
--   * datas como texto ISO-8601 ('YYYY-MM-DD' ou 'YYYY-MM-DDTHH:MM:SS')
--   * enums guardados como texto em pt-BR, restritos por CHECK

CREATE TABLE settings (
    key   TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL
);

CREATE TABLE lawyers (
    id     INTEGER PRIMARY KEY,
    name   TEXT NOT NULL,
    oab    TEXT,
    email  TEXT,
    active INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1))
);

CREATE TABLE clients (
    id         INTEGER PRIMARY KEY,
    kind       TEXT NOT NULL CHECK (kind IN ('PF', 'PJ')),
    name       TEXT NOT NULL,
    cpf_cnpj   TEXT,                       -- só dígitos
    email      TEXT,
    phone      TEXT,
    address    TEXT,
    cep        TEXT,                       -- só dígitos
    city       TEXT,
    state      TEXT CHECK (state IS NULL OR length(state) = 2),
    notes      TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%S', 'now', 'localtime')),
    archived   INTEGER NOT NULL DEFAULT 0 CHECK (archived IN (0, 1))
);
CREATE UNIQUE INDEX idx_clients_cpf_cnpj ON clients(cpf_cnpj) WHERE cpf_cnpj IS NOT NULL AND cpf_cnpj <> '';
CREATE INDEX idx_clients_name ON clients(name COLLATE NOCASE);

CREATE TABLE cases (
    id             INTEGER PRIMARY KEY,
    client_id      INTEGER NOT NULL REFERENCES clients(id) ON DELETE RESTRICT,
    number         TEXT,                   -- CNJ, só dígitos (20)
    court          TEXT,
    area           TEXT NOT NULL CHECK (area IN ('Cível','Trabalhista','Criminal','Tributário',
                                                 'Família','Previdenciário','Empresarial','Consumidor')),
    status         TEXT NOT NULL DEFAULT 'Ativo'
                   CHECK (status IN ('Ativo','Suspenso','Encerrado','Arquivado')),
    opposing_party TEXT,
    value_claim    INTEGER,                -- centavos
    opened_at      TEXT,
    closed_at      TEXT,
    notes          TEXT,
    lawyer_id      INTEGER REFERENCES lawyers(id) ON DELETE SET NULL
);
CREATE UNIQUE INDEX idx_cases_number ON cases(number) WHERE number IS NOT NULL AND number <> '';
CREATE INDEX idx_cases_client ON cases(client_id);
CREATE INDEX idx_cases_status ON cases(status);

CREATE TABLE case_events (
    id          INTEGER PRIMARY KEY,
    case_id     INTEGER NOT NULL REFERENCES cases(id) ON DELETE CASCADE,
    date        TEXT NOT NULL,
    kind        TEXT NOT NULL,
    description TEXT NOT NULL,
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%S', 'now', 'localtime'))
);
CREATE INDEX idx_case_events_case ON case_events(case_id, date DESC);

CREATE TABLE tasks (
    id          INTEGER PRIMARY KEY,
    title       TEXT NOT NULL,
    description TEXT,
    due_date    TEXT,
    priority    TEXT NOT NULL DEFAULT 'Média'
                CHECK (priority IN ('Baixa','Média','Alta','Urgente')),
    status      TEXT NOT NULL DEFAULT 'Pendente'
                CHECK (status IN ('Pendente','Em andamento','Concluída')),
    case_id     INTEGER REFERENCES cases(id) ON DELETE SET NULL,
    client_id   INTEGER REFERENCES clients(id) ON DELETE SET NULL,
    assigned_to INTEGER REFERENCES lawyers(id) ON DELETE SET NULL,
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%S', 'now', 'localtime'))
);
CREATE INDEX idx_tasks_due ON tasks(status, due_date);

CREATE TABLE accounts (
    id              INTEGER PRIMARY KEY,
    name            TEXT NOT NULL UNIQUE,
    kind            TEXT NOT NULL CHECK (kind IN ('cash', 'bank')),
    opening_balance INTEGER NOT NULL DEFAULT 0,   -- centavos
    archived        INTEGER NOT NULL DEFAULT 0 CHECK (archived IN (0, 1))
);

CREATE TABLE categories (
    id        INTEGER PRIMARY KEY,
    name      TEXT NOT NULL,
    direction TEXT NOT NULL CHECK (direction IN ('in', 'out')),
    UNIQUE (name, direction)
);

CREATE TABLE transactions (
    id             INTEGER PRIMARY KEY,
    account_id     INTEGER NOT NULL REFERENCES accounts(id) ON DELETE RESTRICT,
    direction      TEXT NOT NULL CHECK (direction IN ('in', 'out')),
    amount_cents   INTEGER NOT NULL CHECK (amount_cents > 0),
    category       TEXT NOT NULL,
    description    TEXT,
    date           TEXT NOT NULL,
    case_id        INTEGER REFERENCES cases(id) ON DELETE SET NULL,
    client_id      INTEGER REFERENCES clients(id) ON DELETE SET NULL,
    status         TEXT NOT NULL DEFAULT 'Previsto'
                   CHECK (status IN ('Previsto', 'Pago', 'Recebido')),
    payment_method TEXT,
    created_at     TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%S', 'now', 'localtime'))
);
CREATE INDEX idx_tx_date ON transactions(date);
CREATE INDEX idx_tx_account ON transactions(account_id);
CREATE INDEX idx_tx_case ON transactions(case_id);
CREATE INDEX idx_tx_client ON transactions(client_id);

-- Dados iniciais mínimos (não são dados demo)
INSERT INTO settings (key, value) VALUES
    ('firm_name', 'Meu Escritório'),
    ('accent_color', '#1f6feb'),
    ('default_oab', '');

INSERT INTO accounts (name, kind, opening_balance) VALUES ('Caixa', 'cash', 0);

INSERT INTO categories (name, direction) VALUES
    ('Honorários', 'in'),
    ('Reembolso de custas', 'in'),
    ('Outras receitas', 'in'),
    ('Aluguel', 'out'),
    ('Salários', 'out'),
    ('Custas processuais', 'out'),
    ('Impostos', 'out'),
    ('Software e assinaturas', 'out'),
    ('Material de escritório', 'out'),
    ('Outras despesas', 'out');
