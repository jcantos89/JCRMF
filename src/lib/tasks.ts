// Regras de apresentação de tarefas (puras, testáveis).
import { daysBetween } from "./format";

export const PRIORITIES = ["Baixa", "Média", "Alta", "Urgente"] as const;
export const TASK_STATUSES = ["Pendente", "Em andamento", "Concluída"] as const;
export type TaskStatus = (typeof TASK_STATUSES)[number];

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
