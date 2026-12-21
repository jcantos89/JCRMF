-- Fase 11: contratos de honorários (à vista ou parcelados), NFS-e e aviso de cobrança.
--
-- Um contrato gera um lançamento de receita por parcela (transactions.contract_id).
-- As parcelas futuras ficam como "Previsto" (recebíveis); a baixa é sempre manual.
-- Excluir o contrato exclui as parcelas — o app só permite isso quando nenhuma foi recebida.
CREATE TABLE contracts (
    id            INTEGER PRIMARY KEY,
    client_id     INTEGER NOT NULL REFERENCES clients(id) ON DELETE RESTRICT,
    case_id       INTEGER REFERENCES cases(id) ON DELETE SET NULL,
    description   TEXT NOT NULL,
    total_cents   INTEGER NOT NULL CHECK (total_cents > 0),
    payment_kind  TEXT NOT NULL CHECK (payment_kind IN ('avista', 'parcelado')),
    installments  INTEGER NOT NULL CHECK (installments BETWEEN 1 AND 120),
    signed_at     TEXT NOT NULL,
    notes         TEXT,
    created_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%S', 'now', 'localtime')),
    CHECK (payment_kind = 'parcelado' OR installments = 1)
);
CREATE INDEX idx_contracts_client ON contracts(client_id);
CREATE INDEX idx_contracts_case ON contracts(case_id);

--   contract_id             contrato de origem (NULL = lançamento avulso)
--   installment_no          número da parcela (1..n) dentro do contrato
--   nfse_number             número da NFS-e emitida para o recebimento (opcional)
--   collection_reminded_at  quando o aviso de cobrança da véspera foi mostrado; volta a NULL
--                           quando a data muda
ALTER TABLE transactions ADD COLUMN contract_id INTEGER REFERENCES contracts(id) ON DELETE CASCADE;
ALTER TABLE transactions ADD COLUMN installment_no INTEGER
    CHECK (installment_no IS NULL OR installment_no BETWEEN 1 AND 120);
ALTER TABLE transactions ADD COLUMN nfse_number TEXT
    CHECK (nfse_number IS NULL OR length(nfse_number) BETWEEN 1 AND 30);
ALTER TABLE transactions ADD COLUMN collection_reminded_at TEXT;

CREATE INDEX idx_transactions_contract ON transactions(contract_id);
CREATE INDEX idx_transactions_receivable ON transactions(date)
    WHERE direction = 'in' AND status = 'Previsto';
