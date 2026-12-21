// Prazos processuais em dias úteis (CPC arts. 219, 220 e 224; Lei 11.419/2006 art. 4º).
//
// Disponibilização no DJEN em D → publicação no primeiro dia útil seguinte (P) →
// o prazo começa a correr no dia útil seguinte a P. Dia útil: sem fins de semana,
// feriados nacionais e recesso forense (20/12 a 20/01). Feriados locais e
// suspensões do tribunal não entram: o resultado é uma estimativa a conferir.

import type { Priority } from "./tasks";

const pad = (n: number) => String(n).padStart(2, "0");
const iso = (d: Date) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
const fromISO = (s: string) => {
  const [y, m, d] = s.split("-").map(Number);
  return new Date(y, m - 1, d);
};
const addDays = (d: Date, n: number) => new Date(d.getFullYear(), d.getMonth(), d.getDate() + n);

/** Domingo de Páscoa (algoritmo de Meeus/Jones/Butcher). */
export function easter(year: number): Date {
  const a = year % 19;
  const b = Math.floor(year / 100);
  const c = year % 100;
  const d = Math.floor(b / 4);
  const e = b % 4;
  const f = Math.floor((b + 8) / 25);
  const g = Math.floor((b - f + 1) / 3);
  const h = (19 * a + b - d - g + 15) % 30;
  const i = Math.floor(c / 4);
  const k = c % 4;
  const l = (32 + 2 * e + 2 * i - h - k) % 7;
  const m = Math.floor((a + 11 * h + 22 * l) / 451);
  const month = Math.floor((h + l - 7 * m + 114) / 31);
  const day = ((h + l - 7 * m + 114) % 31) + 1;
  return new Date(year, month - 1, day);
}

const cache = new Map<number, Set<string>>();

/** Feriados nacionais e pontos facultativos forenses do ano (AAAA-MM-DD). */
export function holidays(year: number): Set<string> {
  const hit = cache.get(year);
  if (hit) return hit;
  const fixed = ["01-01", "04-21", "05-01", "09-07", "10-12", "11-02", "11-15", "11-20", "12-25"];
  const set = new Set(fixed.map((md) => `${year}-${md}`));
  const e = easter(year);
  // Carnaval (segunda e terça), Sexta-feira Santa, Corpus Christi
  for (const off of [-48, -47, -2, 60]) set.add(iso(addDays(e, off)));
  cache.set(year, set);
  return set;
}

/** Recesso forense: 20/12 a 20/01, inclusive (CPC art. 220). */
export function inRecess(d: Date): boolean {
  const m = d.getMonth() + 1;
  const day = d.getDate();
  return (m === 12 && day >= 20) || (m === 1 && day <= 20);
}

export function isBusinessDay(d: Date): boolean {
  const w = d.getDay();
  if (w === 0 || w === 6) return false;
  if (inRecess(d)) return false;
  return !holidays(d.getFullYear()).has(iso(d));
}

export function nextBusinessDay(d: Date): Date {
  let x = addDays(d, 1);
  while (!isBusinessDay(x)) x = addDays(x, 1);
  return x;
}

export interface Deadline {
  /** Data da publicação (dia útil seguinte à disponibilização). */
  published: string;
  /** Primeiro dia do prazo. */
  start: string;
  /** Último dia do prazo. */
  due: string;
}

/** Prazo de `days` dias úteis a partir da disponibilização no DJEN (AAAA-MM-DD). */
export function deadlineFrom(available: string, days: number): Deadline {
  const published = nextBusinessDay(fromISO(available));
  const start = nextBusinessDay(published);
  let due = start;
  for (let i = 1; i < Math.max(1, Math.floor(days)); i++) due = nextBusinessDay(due);
  return { published: iso(published), start: iso(start), due: iso(due) };
}

/** Dias úteis de hoje até o vencimento (0 = vence hoje; negativo = vencido). */
export function businessDaysLeft(today: string, due: string): number {
  if (due === today) return 0;
  const forward = due > today;
  let d = fromISO(today);
  const end = fromISO(due);
  let n = 0;
  while (forward ? d < end : d > end) {
    d = addDays(d, forward ? 1 : -1);
    if (isBusinessDay(d)) n += forward ? 1 : -1;
  }
  return n;
}

/** Urgência sugerida pelo que resta do prazo, em dias úteis. */
export function suggestPriority(daysLeft: number): Priority {
  if (daysLeft <= 2) return "Urgente";
  if (daysLeft <= 5) return "Alta";
  if (daysLeft <= 10) return "Média";
  return "Baixa";
}

/** Prazos mais comuns (dias úteis). */
export const COMMON_DEADLINES = [5, 10, 15, 30];
