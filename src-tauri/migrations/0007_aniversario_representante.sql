-- v0.2.1: data de nascimento (aniversários) e administrador que assina pela pessoa jurídica.
--   birth_date             'AAAA-MM-DD' (só PF)
--   birthday_notified_year ano do último aviso de aniversário (evita repetir no mesmo ano)
--   rep_*                  qualificação do administrador / representante legal (só PJ)
ALTER TABLE clients ADD COLUMN birth_date TEXT
    CHECK (birth_date IS NULL OR (length(birth_date) = 10 AND birth_date GLOB '[0-9][0-9][0-9][0-9]-[0-1][0-9]-[0-3][0-9]'));
ALTER TABLE clients ADD COLUMN birthday_notified_year INTEGER;
ALTER TABLE clients ADD COLUMN rep_name TEXT;
ALTER TABLE clients ADD COLUMN rep_role TEXT;
ALTER TABLE clients ADD COLUMN rep_sex TEXT CHECK (rep_sex IS NULL OR rep_sex IN ('M', 'F'));
ALTER TABLE clients ADD COLUMN rep_nationality TEXT;
ALTER TABLE clients ADD COLUMN rep_marital_status TEXT;
ALTER TABLE clients ADD COLUMN rep_profession TEXT;
ALTER TABLE clients ADD COLUMN rep_cpf TEXT;
ALTER TABLE clients ADD COLUMN rep_rg TEXT;
ALTER TABLE clients ADD COLUMN rep_rg_issuer TEXT;
ALTER TABLE clients ADD COLUMN rep_address TEXT;

CREATE INDEX idx_clients_birthday ON clients(substr(birth_date, 6, 5)) WHERE birth_date IS NOT NULL;
