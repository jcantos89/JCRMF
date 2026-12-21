// Formatação pt-BR. Dinheiro é sempre inteiro em centavos.

const BRL_GROUP = /\B(?=(\d{3})+(?!\d))/g;

/** 123456 → "R$ 1.234,56"; -5 → "-R$ 0,05". Mesma saída de `domain::money::format_brl`. */
export function formatBRL(cents: number): string {
  if (!Number.isFinite(cents)) return "R$ 0,00";
  const neg = cents < 0;
  const abs = Math.abs(Math.trunc(cents));
  const reais = Math.floor(abs / 100).toString().replace(BRL_GROUP, ".");
  const cent = (abs % 100).toString().padStart(2, "0");
  return `${neg ? "-" : ""}R$ ${reais},${cent}`;
}

/** "1.234,56" | "R$ 10" | "0,5" → centavos. Lança Error com mensagem pt-BR. */
export function parseBRL(input: string): number {
  let s = input.replace("R$", "").replace(/\s+/g, "");
  if (!s) throw new Error("Informe um valor.");
  const neg = s.startsWith("-");
  if (neg) s = s.slice(1);
  s = s.replace(/\./g, "");
  const [int = "", frac = "", ...rest] = s.split(",");
  if (rest.length || frac.length > 2) throw new Error("Use no máximo duas casas decimais.");
  if ((!int && !frac) || !/^\d*$/.test(int) || !/^\d*$/.test(frac)) throw new Error("Valor inválido.");
  const total = Number(int || "0") * 100 + Number(frac.padEnd(2, "0") || "0");
  if (!Number.isSafeInteger(total)) throw new Error("Valor muito alto.");
  return neg ? -total : total;
}

/** "2024-03-07" ou "2024-03-07T10:00:00" → "07/03/2024". Vazio → "". */
export function formatDate(iso: string | null | undefined): string {
  if (!iso) return "";
  const m = /^(\d{4})-(\d{2})-(\d{2})/.exec(iso);
  return m ? `${m[3]}/${m[2]}/${m[1]}` : "";
}

/** "07/03/2024" → "2024-03-07"; inválida → null. */
export function parseDateBR(br: string): string | null {
  const m = /^(\d{2})\/(\d{2})\/(\d{4})$/.exec(br.trim());
  if (!m) return null;
  const [, d, mo, y] = m;
  const dt = new Date(Number(y), Number(mo) - 1, Number(d));
  if (dt.getFullYear() !== Number(y) || dt.getMonth() !== Number(mo) - 1 || dt.getDate() !== Number(d)) {
    return null;
  }
  return `${y}-${mo}-${d}`;
}

/** Data local de hoje em ISO (sem fuso UTC). */
export function todayISO(now: Date = new Date()): string {
  const p = (n: number) => n.toString().padStart(2, "0");
  return `${now.getFullYear()}-${p(now.getMonth() + 1)}-${p(now.getDate())}`;
}

const LONG_DATE = new Intl.DateTimeFormat("pt-BR", { weekday: "long", day: "numeric", month: "long" });
export function formatLongDate(d: Date = new Date()): string {
  const s = LONG_DATE.format(d);
  return s.charAt(0).toUpperCase() + s.slice(1);
}
