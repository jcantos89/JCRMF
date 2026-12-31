-- v0.2.1: preço do contrato com tributos e juros do parcelamento, encargos de mora e dados para
-- gerar o texto completo do contrato.
--   fee_cents         honorários (antes dos tributos); total_cents segue sendo o preço final
--   ibs_cbs_cents     IBS/CBS (7,35% dos honorários), somado ao preço
--   inss_cents        contribuição previdenciária (11% dos honorários), somada ao preço
--   interest_bp       juros simples do parcelamento, em pontos-base ao mês (0 = sem juros; 100 = 1%)
--   interest_cents    valor dos juros do parcelamento
--   late_fine_bp      multa por atraso (1000 = 10%)
--   late_interest_bp  juros de mora ao mês (100 = 1%)
--   late_index        índice de correção monetária ('' = sem correção)
--   lawyer_id         advogado contratado (assina o contrato)
--   forum             comarca do foro de eleição ("São Paulo/SP")
--   object            serviços contratados (cláusula do objeto); vazio = derivado do processo
ALTER TABLE contracts ADD COLUMN fee_cents INTEGER CHECK (fee_cents IS NULL OR fee_cents > 0);
ALTER TABLE contracts ADD COLUMN ibs_cbs_cents INTEGER NOT NULL DEFAULT 0 CHECK (ibs_cbs_cents >= 0);
ALTER TABLE contracts ADD COLUMN inss_cents INTEGER NOT NULL DEFAULT 0 CHECK (inss_cents >= 0);
ALTER TABLE contracts ADD COLUMN interest_bp INTEGER NOT NULL DEFAULT 0 CHECK (interest_bp BETWEEN 0 AND 1000);
ALTER TABLE contracts ADD COLUMN interest_cents INTEGER NOT NULL DEFAULT 0 CHECK (interest_cents >= 0);
ALTER TABLE contracts ADD COLUMN late_fine_bp INTEGER NOT NULL DEFAULT 1000 CHECK (late_fine_bp BETWEEN 0 AND 10000);
ALTER TABLE contracts ADD COLUMN late_interest_bp INTEGER NOT NULL DEFAULT 100 CHECK (late_interest_bp BETWEEN 0 AND 1000);
ALTER TABLE contracts ADD COLUMN late_index TEXT NOT NULL DEFAULT 'IPCA';
ALTER TABLE contracts ADD COLUMN lawyer_id INTEGER REFERENCES lawyers(id) ON DELETE SET NULL;
ALTER TABLE contracts ADD COLUMN forum TEXT;
ALTER TABLE contracts ADD COLUMN object TEXT;

-- contratos antigos: o valor total era só honorários
UPDATE contracts SET fee_cents = total_cents WHERE fee_cents IS NULL;
