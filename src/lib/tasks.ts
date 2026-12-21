// Regras de apresentação de tarefas (puras, testáveis).
import { daysBetween } from "./format";

export const PRIORITIES = ["Baixa", "Média", "Alta", "Urgente"] as const;
export const TASK_STATUSES = ["Pendente", "Em andamento", "Concluída"] as const;
export type TaskStatus = (typeof TASK_STATUSES)[number];
export type Priority = (typeof PRIORITIES)[number];

export type Bucket = "atrasadas" | "hoje" | "semana" | "depois" | "sem_prazo" | "concluidas";

export const BUCKET_LABELS: Record<Bucket, string> = {
  atrasadas: "Atrasadas",
  hoje: "Hoje",
  semana: "Próximos 7 dias",
  depois: "Depois",
  sem_prazo: "Sem prazo",
  concluidas: "Concluídas",
};

export const BUCKET_ORDER: Bucket[] = ["atrasadas", "hoje", "semana", "depois", "sem_prazo", "concluidas"];

export function bucketOf(t: { due_date: string | null; status: string }, today: string): Bucket {
  if (t.status === "Concluída") return "concluidas";
  if (!t.due_date) return "sem_prazo";
  const d = daysBetween(today, t.due_date);
  if (d < 0) return "atrasadas";
  if (d === 0) return "hoje";
  if (d <= 7) return "semana";
  return "depois";
}

export function groupTasks<T extends { due_date: string | null; status: string }>(
  tasks: T[],
  today: string,
): { bucket: Bucket; label: string; items: T[] }[] {
  const map = new Map<Bucket, T[]>();
  for (const t of tasks) {
    const b = bucketOf(t, today);
    (map.get(b) ?? map.set(b, []).get(b)!).push(t);
  }
  return BUCKET_ORDER.filter((b) => map.has(b)).map((b) => ({ bucket: b, label: BUCKET_LABELS[b], items: map.get(b)! }));
}

/** Texto curto do prazo: "Hoje", "Amanhã", "Atrasada há 3 dias", "Seg, 28/12". */
export function dueLabel(due: string | null, status: string, today: string): string {
  if (!due) return "Sem prazo";
  const d = daysBetween(today, due);
  const [y, m, day] = due.split("-");
  const date = `${day}/${m}${y !== today.slice(0, 4) ? `/${y}` : ""}`;
  if (status === "Concluída") return date;
  if (d === 0) return "Hoje";
  if (d === 1) return "Amanhã";
  if (d === -1) return "Atrasada · ontem";
  if (d < 0) return `Atrasada há ${-d} dias`;
  if (d <= 6) {
    const wd = new Date(Number(y), Number(m) - 1, Number(day)).toLocaleDateString("pt-BR", { weekday: "short" });
    return `${wd.replace(".", "")}, ${date}`;
  }
  return date;
}

export const nextStatus = (s: string): TaskStatus =>
  s === "Pendente" ? "Em andamento" : s === "Em andamento" ? "Concluída" : "Pendente";

/** Antecedências do lembrete (minutos) — as mesmas que o núcleo aceita. */
export const REMINDERS: [number, string][] = [
  [5, "5 minutos antes"],
  [10, "10 minutos antes"],
  [15, "15 minutos antes"],
  [20, "20 minutos antes"],
  [25, "25 minutos antes"],
  [30, "30 minutos antes"],
  [60, "1 hora antes"],
  [300, "5 horas antes"],
  [1440, "1 dia antes"],
  [10080, "1 semana antes"],
];

/** Rótulo curto: "15 min", "1 h", "5 h", "1 dia", "1 semana". */
export function reminderShort(m: number): string {
  if (m < 60) return `${m} min`;
  if (m < 1440) return `${m / 60} h`;
  if (m < 10080) return m === 1440 ? "1 dia" : `${m / 1440} dias`;
  return "1 semana";
}

/** Máscara de hora enquanto digita: "930" → "93:0", "0930" → "09:30". */
export function maskTime(v: string): string {
  const d = v.replace(/\D/g, "").slice(0, 4);
  return d.length > 2 ? `${d.slice(0, 2)}:${d.slice(2)}` : d;
}

/** "9:30", "0930", "09:30" → "09:30"; inválida → null. Vazia → "". */
export function normalizeTime(v: string): string | null {
  const s = v.trim();
  if (!s) return "";
  const m = /^(\d{1,2}):?(\d{2})$/.exec(s);
  if (!m) return null;
  const h = Number(m[1]);
  const min = Number(m[2]);
  if (h > 23 || min > 59) return null;
  return `${String(h).padStart(2, "0")}:${m[2]}`;
}
