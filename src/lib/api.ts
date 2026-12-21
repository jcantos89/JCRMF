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

// ---------------------------------------------------------------- processos
export interface Lawyer {
  id: number;
  name: string;
  oab: string | null;
  email: string | null;
  active: boolean;
}

export interface Case {
  id: number;
  client_id: number;
  client_name: string;
  number: string | null;
  court: string | null;
  area: string;
  status: string;
  opposing_party: string | null;
  value_claim: number | null;
  opened_at: string | null;
  closed_at: string | null;
  notes: string | null;
  lawyer_id: number | null;
  lawyer_name: string | null;
}

export type CaseInput = Omit<Case, "id" | "client_name" | "lawyer_name">;

export interface CaseFilter {
  query?: string;
  status?: string | null;
  area?: string | null;
  lawyer_id?: number | null;
  client_id?: number | null;
}

export interface CaseListItem {
  id: number;
  number: string | null;
  client_id: number;
  client_name: string;
  area: string;
  status: string;
  court: string | null;
  opposing_party: string | null;
  value_claim: number | null;
  opened_at: string | null;
  lawyer_name: string | null;
  last_event_date: string | null;
  open_tasks: number;
}

export interface CaseEvent {
  id: number;
  case_id: number;
  date: string;
  kind: string;
  description: string;
  created_at: string;
}

export interface EventInput {
  date: string;
  kind: string;
  description: string;
}

export interface CaseDetail {
  case: Case;
  events: CaseEvent[];
  tasks: TaskSummary[];
  transactions: TxSummary[];
  finance: ClientDetail["finance"];
}

// ---------------------------------------------------------------- tarefas
export interface Task {
  id: number;
  title: string;
  description: string | null;
  due_date: string | null;
  priority: string;
  status: string;
  case_id: number | null;
  case_number: string | null;
  client_id: number | null;
  client_name: string | null;
  assigned_to: number | null;
  assignee_name: string | null;
  created_at: string;
}

export type TaskInput = Pick<
  Task,
  "title" | "description" | "due_date" | "priority" | "status" | "case_id" | "client_id" | "assigned_to"
>;

export interface TaskFilter {
  query?: string;
  status?: string | null;
  priority?: string | null;
  assigned_to?: number | null;
  case_id?: number | null;
  client_id?: number | null;
  include_done?: boolean;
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
  cases: {
    list: (filter: CaseFilter) => call<CaseListItem[]>("cases_list", { filter }),
    detail: (id: number) => call<CaseDetail>("cases_detail", { id }),
    create: (input: CaseInput) => call<Case>("cases_create", { input }),
    update: (id: number, input: CaseInput) => call<Case>("cases_update", { id, input }),
    setStatus: (id: number, status: string) => call<Case>("cases_set_status", { id, status }),
    remove: (id: number) => call<void>("cases_delete", { id }),
    addEvent: (caseId: number, input: EventInput) => call<CaseEvent>("case_events_add", { caseId, input }),
    updateEvent: (id: number, input: EventInput) => call<CaseEvent>("case_events_update", { id, input }),
    removeEvent: (id: number) => call<void>("case_events_delete", { id }),
  },
  tasks: {
    list: (filter: TaskFilter) => call<Task[]>("tasks_list", { filter }),
    create: (input: TaskInput) => call<Task>("tasks_create", { input }),
    update: (id: number, input: TaskInput) => call<Task>("tasks_update", { id, input }),
    setStatus: (id: number, status: string) => call<Task>("tasks_set_status", { id, status }),
    remove: (id: number) => call<void>("tasks_delete", { id }),
  },
  lawyers: {
    list: () => call<Lawyer[]>("lawyers_list"),
  },
  dev: {
    seed: () => call<SeedReport>("seed_demo"),
    hasData: () => call<boolean>("has_data"),
  },
};
