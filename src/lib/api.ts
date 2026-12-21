// Camada fina sobre `invoke`. Toda chamada ao backend passa por aqui.
import { invoke } from "@tauri-apps/api/core";

export interface AppError {
  code: string;
  message: string;
}

/** Converte qualquer erro em mensagem pt-BR exibível. */
export function errorMessage(e: unknown): string {
  if (e && typeof e === "object" && "message" in e) return String((e as AppError).message);
  if (typeof e === "string") return e;
  return "Ocorreu um erro inesperado.";
}

export interface AppInfo {
  version: string;
  schema_version: number;
  data_dir: string;
  db_file: string;
}

export type Settings = Record<string, string>;

export interface SearchHit {
  kind: "client" | "case";
  id: number;
  title: string;
  subtitle: string | null;
}

/** Fora do Tauri (ex.: `npm run dev` no navegador) os comandos não existem. */
export const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!inTauri) throw { code: "no_backend", message: "Backend indisponível (abra pelo aplicativo)." };
  return invoke<T>(cmd, args);
}

// ---------------------------------------------------------------- clientes
export type PersonKind = "PF" | "PJ";

export interface Client {
  id: number;
  kind: PersonKind;
  name: string;
  cpf_cnpj: string | null;
  email: string | null;
  phone: string | null;
  address: string | null;
  cep: string | null;
  city: string | null;
  state: string | null;
  notes: string | null;
  created_at: string;
  archived: boolean;
}

export type ClientInput = Omit<Client, "id" | "created_at" | "archived">;

export interface ClientFilter {
  query?: string;
  kind?: PersonKind | null;
  archived?: boolean;
}

export interface ClientListItem {
  id: number;
  kind: PersonKind;
  name: string;
  cpf_cnpj: string | null;
  email: string | null;
  phone: string | null;
  city: string | null;
  state: string | null;
  archived: boolean;
  active_cases: number;
  open_tasks: number;
}

export interface CaseSummary {
  id: number;
  number: string | null;
  area: string;
  status: string;
  court: string | null;
  opposing_party: string | null;
  opened_at: string | null;
}

export interface TaskSummary {
  id: number;
  title: string;
  due_date: string | null;
  priority: string;
  status: string;
  case_id: number | null;
}

export interface TxSummary {
  id: number;
  date: string;
  direction: "in" | "out";
  amount_cents: number;
  category: string;
  description: string | null;
  status: string;
  case_id: number | null;
}

export interface ClientDetail {
  client: Client;
  cases: CaseSummary[];
  tasks: TaskSummary[];
  transactions: TxSummary[];
  finance: { received: number; paid: number; to_receive: number; to_pay: number; result: number };
}

export interface SeedReport {
  lawyers: number;
  clients: number;
  cases: number;
  events: number;
  tasks: number;
  transactions: number;
}

export const api = {
  appInfo: () => call<AppInfo>("app_info"),
  settings: {
    get: () => call<Settings>("settings_get"),
    set: (key: string, value: string) => call<void>("settings_set", { key, value }),
  },
  search: (query: string) => call<SearchHit[]>("global_search", { query }),
  clients: {
    list: (filter: ClientFilter) => call<ClientListItem[]>("clients_list", { filter }),
    detail: (id: number) => call<ClientDetail>("clients_detail", { id }),
    create: (input: ClientInput) => call<Client>("clients_create", { input }),
    update: (id: number, input: ClientInput) => call<Client>("clients_update", { id, input }),
    setArchived: (id: number, archived: boolean) => call<Client>("clients_set_archived", { id, archived }),
    remove: (id: number) => call<void>("clients_delete", { id }),
  },
  dev: {
    seed: () => call<SeedReport>("seed_demo"),
    hasData: () => call<boolean>("has_data"),
  },
};
