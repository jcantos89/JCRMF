// Período e filtros do Financeiro: compartilhados entre as abas e preservados ao navegar.
import type { Direction } from "./api";
import { currentPeriod, type Period } from "./finance";
import { todayISO } from "./format";

class FinState {
  period = $state<Period>(currentPeriod(todayISO()));
  query = $state("");
  direction = $state<Direction | null>(null);
  /** "Previsto" | "Realizado" | null */
  status = $state<string | null>(null);
  accountId = $state<number | null>(null);
  category = $state<string | null>(null);

  get filtered() {
    return !!(this.query.trim() || this.direction || this.status || this.accountId || this.category);
  }

  clearFilters() {
    this.query = "";
    this.direction = null;
    this.status = null;
    this.accountId = null;
    this.category = null;
  }
}

export const fin = new FinState();
