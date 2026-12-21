-- Procurações geradas pelo app (Ferramentas do cliente).
-- A mais recente de cada cliente aparece na ficha com os poderes marcados.
CREATE TABLE powers_of_attorney (
    id          INTEGER PRIMARY KEY,
    client_id   INTEGER NOT NULL REFERENCES clients(id) ON DELETE CASCADE,
    lawyer_ids  TEXT NOT NULL,              -- JSON: [1, 2]
    lawyer_names TEXT NOT NULL,             -- JSON: nomes na data da geração
    powers      TEXT NOT NULL,              -- JSON: chaves de domain::pecas::POWERS
    special     TEXT,                       -- poderes específicos em texto livre
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%S', 'now', 'localtime'))
);
CREATE INDEX idx_powers_of_attorney_client ON powers_of_attorney(client_id, created_at);
