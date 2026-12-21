-- v0.1.1 — qualificação de clientes e advogados; processos extrajudiciais e novas áreas.
-- Aplicada com foreign_keys=OFF (ver migrations.rs) e conferida com foreign_key_check.

-- Clientes (pessoa física): dados para a qualificação nas peças.
ALTER TABLE clients ADD COLUMN sex TEXT CHECK (sex IS NULL OR sex IN ('M', 'F'));
ALTER TABLE clients ADD COLUMN rg TEXT;
ALTER TABLE clients ADD COLUMN rg_issuer TEXT;        -- ex.: SSP/SP
ALTER TABLE clients ADD COLUMN nationality TEXT;      -- forma masculina: brasileiro, português…
ALTER TABLE clients ADD COLUMN profession TEXT;
ALTER TABLE clients ADD COLUMN marital_status TEXT;   -- chave: solteiro, casado, divorciado, viuvo, separado, uniao_estavel

-- Advogados: cadastro completo para a qualificação.
ALTER TABLE lawyers ADD COLUMN oab_uf TEXT CHECK (oab_uf IS NULL OR length(oab_uf) = 2);
ALTER TABLE lawyers ADD COLUMN sex TEXT CHECK (sex IS NULL OR sex IN ('M', 'F'));
ALTER TABLE lawyers ADD COLUMN marital_status TEXT;
ALTER TABLE lawyers ADD COLUMN office_address TEXT;

-- OAB antiga em texto livre: "SP 123.456" ou "123.456/SP" → número + UF.
UPDATE lawyers
   SET oab_uf = upper(substr(trim(oab), 1, 2)),
       oab    = trim(substr(trim(oab), 3))
 WHERE trim(oab) GLOB '[A-Za-z][A-Za-z] *';
UPDATE lawyers
   SET oab_uf = upper(substr(trim(oab), -2)),
       oab    = trim(substr(trim(oab), 1, length(trim(oab)) - 3))
 WHERE oab_uf IS NULL AND trim(oab) GLOB '*/[A-Za-z][A-Za-z]';

-- Processos: nova coluna kind (Judicial/Extrajudicial). A área deixa de ter CHECK no banco:
-- a lista vive em domain/legal.rs, assim novas áreas não exigem recriar a tabela.
CREATE TABLE cases_new (
    id             INTEGER PRIMARY KEY,
    client_id      INTEGER NOT NULL REFERENCES clients(id) ON DELETE RESTRICT,
    kind           TEXT NOT NULL DEFAULT 'Judicial' CHECK (kind IN ('Judicial', 'Extrajudicial')),
    number         TEXT,                   -- judicial: CNJ, só dígitos (20); extrajudicial: texto livre
    court          TEXT,                   -- judicial: vara/tribunal; extrajudicial: órgão/cartório
    area           TEXT NOT NULL,
    status         TEXT NOT NULL DEFAULT 'Ativo'
                   CHECK (status IN ('Ativo','Suspenso','Encerrado','Arquivado')),
    opposing_party TEXT,
    value_claim    INTEGER,                -- centavos
    opened_at      TEXT,
    closed_at      TEXT,
    notes          TEXT,
    lawyer_id      INTEGER REFERENCES lawyers(id) ON DELETE SET NULL
);
INSERT INTO cases_new (id, client_id, kind, number, court, area, status, opposing_party,
                       value_claim, opened_at, closed_at, notes, lawyer_id)
SELECT id, client_id, 'Judicial', number, court, area, status, opposing_party,
       value_claim, opened_at, closed_at, notes, lawyer_id
  FROM cases;
DROP TABLE cases;
ALTER TABLE cases_new RENAME TO cases;
CREATE UNIQUE INDEX idx_cases_number ON cases(number) WHERE number IS NOT NULL AND number <> '';
CREATE INDEX idx_cases_client ON cases(client_id);
CREATE INDEX idx_cases_status ON cases(status);
