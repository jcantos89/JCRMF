-- Fase 10: hora do prazo e lembrete das tarefas.
--   due_time          'HH:MM' (opcional; obrigatória quando há lembrete)
--   reminder_minutes  antecedência do lembrete, em minutos (NULL = sem lembrete)
--   reminder_sent_at  quando o lembrete foi mostrado (NULL = ainda não); volta a NULL
--                     quando prazo ou antecedência mudam.
ALTER TABLE tasks ADD COLUMN due_time TEXT
    CHECK (due_time IS NULL OR (length(due_time) = 5 AND due_time GLOB '[0-2][0-9]:[0-5][0-9]'));
ALTER TABLE tasks ADD COLUMN reminder_minutes INTEGER
    CHECK (reminder_minutes IS NULL OR reminder_minutes IN (5, 10, 15, 20, 25, 30, 60, 300, 1440, 10080));
ALTER TABLE tasks ADD COLUMN reminder_sent_at TEXT;

CREATE INDEX idx_tasks_reminder ON tasks(reminder_sent_at, status)
    WHERE reminder_minutes IS NOT NULL;
