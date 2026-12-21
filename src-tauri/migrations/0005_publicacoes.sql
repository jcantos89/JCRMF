-- Fase 13: publicações do DJEN (Diário de Justiça Eletrônico Nacional, CNJ).
--
-- Guardadas localmente para consulta sem internet. `djen_id` é o identificador da comunicação
-- na API pública (comunicaapi.pje.jus.br); buscar de novo atualiza, não duplica.
-- O processo e o cliente são ligados na consulta, pelo número CNJ (`case_number` = cases.number).
CREATE TABLE publications (
    id             INTEGER PRIMARY KEY,
    djen_id        INTEGER NOT NULL UNIQUE,
    hash           TEXT,
    date           TEXT NOT NULL,          -- data de disponibilização (AAAA-MM-DD)
    court          TEXT,                   -- sigla do tribunal (TJSP, TRT2…)
    organ          TEXT,                   -- órgão/vara
    kind           TEXT,                   -- tipo de comunicação (Intimação, Edital…)
    doc_type       TEXT,                   -- tipo de documento (Despacho, Sentença…)
    class_name     TEXT,                   -- classe processual
    case_number    TEXT,                   -- só dígitos (20)
    text           TEXT NOT NULL,
    link           TEXT,
    parties        TEXT,                   -- destinatários, separados por "; "
    lawyers_text   TEXT,                   -- advogados citados na publicação, "Nome (OAB 123/SP)"
    fetched_at     TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%S', 'now', 'localtime')),
    read_at        TEXT,
    task_id        INTEGER REFERENCES tasks(id) ON DELETE SET NULL
);
CREATE INDEX idx_publications_date ON publications(date);
CREATE INDEX idx_publications_case ON publications(case_number);

-- Quais advogados do escritório foram encontrados em cada publicação (pela OAB/UF da busca).
CREATE TABLE publication_lawyers (
    publication_id INTEGER NOT NULL REFERENCES publications(id) ON DELETE CASCADE,
    lawyer_id      INTEGER NOT NULL REFERENCES lawyers(id) ON DELETE CASCADE,
    PRIMARY KEY (publication_id, lawyer_id)
);
CREATE INDEX idx_publication_lawyers_lawyer ON publication_lawyers(lawyer_id);
