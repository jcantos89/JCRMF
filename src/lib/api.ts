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
  tray_available: boolean;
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
  /** Qualificação (só pessoa física). */
  sex: Sex | null;
  rg: string | null;
  rg_issuer: string | null;
  nationality: string | null;
  profession: string | null;
  marital_status: string | null;
  /** 'AAAA-MM-DD' (só pessoa física). */
  birth_date: string | null;
  /** Administrador que assina pela pessoa jurídica (só PJ). */
  rep_name: string | null;
  rep_role: string | null;
  rep_sex: Sex | null;
  rep_nationality: string | null;
  rep_marital_status: string | null;
  rep_profession: string | null;
  rep_cpf: string | null;
  rep_rg: string | null;
  rep_rg_issuer: string | null;
  rep_address: string | null;
}

export type Sex = "M" | "F";

export type ClientInput = Omit<Client, "id" | "created_at" | "archived">;

/** Aniversariante (hoje e próximos dias). */
export interface Birthday {
  client_id: number;
  name: string;
  phone: string | null;
  birth_date: string;
  date: string;
  age: number;
  days_left: number;
}

/** Texto da qualificação (já copiado) e o que faltou no cadastro. */
export interface Qualification {
  text: string;
  missing: string[];
}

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
  oab_uf: string | null;
  sex: Sex | null;
  marital_status: string | null;
  office_address: string | null;
  email: string | null;
  active: boolean;
  /** processos em que é responsável */
  cases: number;
}

export interface LawyerInput {
  name: string;
  oab: string;
  oab_uf: string;
  sex: Sex | "";
  marital_status: string;
  office_address: string;
  email: string;
}

export type CaseKind = "Judicial" | "Extrajudicial";

export interface Case {
  id: number;
  client_id: number;
  client_name: string;
  kind: CaseKind;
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
  kind: CaseKind;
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
  /** "HH:MM" */
  due_time: string | null;
  /** antecedência do lembrete, em minutos */
  reminder_minutes: number | null;
  reminder_sent_at: string | null;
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
  | "title"
  | "description"
  | "due_date"
  | "due_time"
  | "reminder_minutes"
  | "priority"
  | "status"
  | "case_id"
  | "client_id"
  | "assigned_to"
>;

/** Lembrete disparado pelo núcleo (evento "reminder"). */
export interface ReminderMessage {
  task_id: number;
  title: string;
  body: string;
}

export interface TaskFilter {
  query?: string;
  status?: string | null;
  priority?: string | null;
  assigned_to?: number | null;
  case_id?: number | null;
  client_id?: number | null;
  include_done?: boolean;
}

// ---------------------------------------------------------------- financeiro
export type Direction = "in" | "out";

export interface Balance {
  current: number;
  projected: number;
  income_settled: number;
  expense_settled: number;
  income_pending: number;
  expense_pending: number;
}

export interface Account {
  id: number;
  name: string;
  kind: "cash" | "bank";
  opening_balance: number;
  archived: boolean;
  balance: Balance;
  tx_count: number;
}

export type AccountInput = Pick<Account, "name" | "kind" | "opening_balance">;

export interface Category {
  id: number;
  name: string;
  direction: Direction;
  usage: number;
}

export type CategoryInput = Pick<Category, "name" | "direction">;

export interface Transaction {
  id: number;
  account_id: number;
  account_name: string;
  direction: Direction;
  amount_cents: number;
  category: string;
  description: string | null;
  date: string;
  case_id: number | null;
  case_number: string | null;
  client_id: number | null;
  client_name: string | null;
  status: string;
  payment_method: string | null;
  created_at: string;
  contract_id: number | null;
  installment_no: number | null;
  /** Total de parcelas do contrato de origem. */
  installments: number | null;
  nfse_number: string | null;
}

export type TransactionInput = Pick<
  Transaction,
  | "account_id" | "direction" | "amount_cents" | "category" | "description" | "date" | "case_id" | "client_id"
  | "status" | "payment_method" | "nfse_number"
>;

export type PaymentKind = "avista" | "parcelado";

export interface Contract {
  id: number;
  client_id: number;
  client_name: string;
  case_id: number | null;
  case_number: string | null;
  description: string;
  total_cents: number;
  payment_kind: PaymentKind;
  installments: number;
  signed_at: string;
  notes: string | null;
  created_at: string;
  scheduled_cents: number;
  received_cents: number;
  pending_cents: number;
  overdue_cents: number;
  received_count: number;
  parcel_count: number;
  next_due: string | null;
  /** Honorários (antes dos tributos). */
  fee_cents: number;
  ibs_cbs_cents: number;
  inss_cents: number;
  /** Juros do parcelamento ao mês em pontos-base (0 = sem juros). */
  interest_bp: number;
  interest_cents: number;
  late_fine_bp: number;
  late_interest_bp: number;
  late_index: string;
  lawyer_id: number | null;
  lawyer_name: string | null;
  forum: string | null;
  object: string | null;
}

/** Cláusulas editáveis do contrato (texto completo). */
export interface ContractTerms {
  object: string | null;
  lawyer_id: number | null;
  forum: string | null;
  late_fine_bp: number;
  late_interest_bp: number;
  /** "IPCA" | "INPC" | "IGP-M" | "" (sem correção) */
  late_index: string;
}

export interface ContractDetail extends Contract {
  parcels: Transaction[];
}

export interface ContractInput {
  client_id: number;
  case_id: number | null;
  description: string;
  total_cents: number;
  payment_kind: PaymentKind;
  installments: number;
  signed_at: string;
  due_dates: string[];
  first_paid: boolean;
  account_id: number;
  category: string;
  payment_method: string | null;
  notes: string | null;
  /** Honorários; o núcleo calcula o preço final. */
  fee_cents: number;
  ibs_cbs: boolean;
  inss: boolean;
  with_interest: boolean;
  terms: ContractTerms;
}

export interface ContractUpdate {
  description: string;
  case_id: number | null;
  notes: string | null;
  terms?: ContractTerms;
}

export interface ContractFilter {
  client_id?: number | null;
  case_id?: number | null;
  /** "aberto" | "quitado" */
  status?: string | null;
  query?: string | null;
}

export interface CollectionMessage {
  transaction_id: number;
  title: string;
  body: string;
}

export interface ExportResult {
  rows: number;
  files: number;
  /** Carnê-Leão: recebimentos sem CPF/CNPJ válido do cliente, deixados de fora. */
  skipped_no_doc: number;
  /** Carnê-Leão: despesas sem conta no plano padrão, deixadas para o contador. */
  skipped_expenses: number;
}

export interface TransactionFilter {
  date_from?: string | null;
  date_to?: string | null;
  account_id?: number | null;
  category?: string | null;
  direction?: Direction | null;
  /** "Previsto" | "Realizado" */
  status?: string | null;
  client_id?: number | null;
  case_id?: number | null;
  query?: string | null;
}

export interface Totals {
  income: number;
  expense: number;
  net: number;
  count: number;
}

export interface Ledger {
  items: Transaction[];
  totals: Totals;
}

export interface Summary {
  income: number;
  expense: number;
  balance: number;
  income_pending: number;
  expense_pending: number;
  income_overdue: number;
  expense_overdue: number;
  fees: number;
}

export interface PnlRow {
  id: number;
  label: string;
  sublabel: string | null;
  received: number;
  paid: number;
  to_receive: number;
  to_pay: number;
  result: number;
}

export interface PnlFilter {
  date_from?: string | null;
  date_to?: string | null;
}

// ---------------------------------------------------------------- dashboard
export interface RecentEvent {
  id: number;
  case_id: number;
  case_number: string | null;
  client_name: string;
  date: string;
  kind: string;
  description: string;
}

export interface MonthPoint {
  month: string; // "AAAA-MM"
  income: number;
  expense: number;
}

export interface Overview {
  today: string;
  counts: { active_clients: number; active_cases: number; open_tasks: number; overdue_tasks: number; today_tasks: number };
  cash: number;
  month: Summary;
  overdue_receivable: number;
  overdue_payable: number;
  agenda: Task[];
  due: Transaction[];
  recent_events: RecentEvent[];
  monthly: MonthPoint[];
  /** Aniversariantes de hoje e dos próximos 7 dias. */
  birthdays: Birthday[];
}

// ---------------------------------------------------------------- manutenção
export interface BackupManifest {
  app: string;
  format: number;
  app_version: string;
  schema_version: number;
  created_at: string;
  counts: { clients: number; cases: number; tasks: number; transactions: number; lawyers?: number };
}

export interface BackupInfo {
  file_name: string;
  size: number;
  manifest: BackupManifest;
}

export interface LocalBackup {
  name: string;
  kind: "auto" | "safety";
  size: number;
  modified: string;
}

export interface ResetReport {
  safety_copy: string | null;
  seed: SeedReport | null;
}

export interface SeedReport {
  lawyers: number;
  clients: number;
  cases: number;
  events: number;
  tasks: number;
  transactions: number;
}

export interface PowerOfAttorney {
  id: number;
  client_id: number;
  lawyer_ids: number[];
  lawyer_names: string[];
  powers: string[];
  special: string | null;
  created_at: string;
}

export interface PowersInfo {
  last: PowerOfAttorney | null;
  suggested_lawyer_ids: number[];
  /** [chave, rótulo] na ordem do texto */
  catalog: [string, string][];
}

export interface PowerOfAttorneyInput {
  lawyer_ids: number[];
  powers: string[];
  special: string | null;
}

export interface DocumentText {
  text: string;
  missing: string[];
}

export interface Publication {
  id: number;
  djen_id: number;
  hash: string | null;
  /** AAAA-MM-DD (disponibilização no DJEN) */
  date: string;
  court: string | null;
  organ: string | null;
  kind: string | null;
  doc_type: string | null;
  class_name: string | null;
  case_number: string | null;
  text: string;
  link: string | null;
  parties: string[];
  lawyers: string[];
  case_id: number | null;
  client_id: number | null;
  client_name: string | null;
  read_at: string | null;
  task_id: number | null;
  task_status: string | null;
  fetched_at: string;
}

export interface PublicationFilter {
  date_from?: string | null;
  date_to?: string | null;
  lawyer_id?: number | null;
  query?: string | null;
}

export interface SyncResult {
  fetched: number;
  new: number;
  lawyers: number;
  errors: string[];
  date_from: string;
  date_to: string;
}

export interface PublicationsStatus {
  last_sync: string | null;
  unread: number;
}

export const api = {
  appInfo: () => call<AppInfo>("app_info"),
  quit: () => call<void>("app_quit"),
  testNotification: () => call<void>("notifications_test"),
  copyText: (text: string) => call<void>("clipboard_write", { text }),
  /** WhatsApp com a mensagem pronta (o núcleo monta e abre o link). */
  whatsapp: {
    charge: (transactionId: number) => call<void>("whatsapp_charge", { transactionId }),
    birthday: (clientId: number) => call<void>("whatsapp_birthday", { clientId }),
  },
  birthdays: (days?: number) => call<Birthday[]>("birthdays_upcoming", { days: days ?? null }),
  settings: {
    get: () => call<Settings>("settings_get"),
    set: (key: string, value: string) => call<void>("settings_set", { key, value }),
  },
  search: (query: string) => call<SearchHit[]>("global_search", { query }),
  dashboard: () => call<Overview>("dashboard_overview"),
  clients: {
    list: (filter: ClientFilter) => call<ClientListItem[]>("clients_list", { filter }),
    detail: (id: number) => call<ClientDetail>("clients_detail", { id }),
    create: (input: ClientInput) => call<Client>("clients_create", { input }),
    update: (id: number, input: ClientInput) => call<Client>("clients_update", { id, input }),
    setArchived: (id: number, archived: boolean) => call<Client>("clients_set_archived", { id, archived }),
    remove: (id: number) => call<void>("clients_delete", { id }),
    /** Gera a qualificação completa e copia para a área de transferência. */
    copyQualification: (id: number) => call<Qualification>("clients_qualification_copy", { id }),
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
    get: (id: number) => call<Task>("tasks_get", { id }),
    create: (input: TaskInput) => call<Task>("tasks_create", { input }),
    update: (id: number, input: TaskInput) => call<Task>("tasks_update", { id, input }),
    setStatus: (id: number, status: string) => call<Task>("tasks_set_status", { id, status }),
    remove: (id: number) => call<void>("tasks_delete", { id }),
  },
  finance: {
    accounts: (includeArchived = false) => call<Account[]>("accounts_list", { includeArchived }),
    createAccount: (input: AccountInput) => call<Account>("accounts_create", { input }),
    updateAccount: (id: number, input: AccountInput) => call<Account>("accounts_update", { id, input }),
    setAccountArchived: (id: number, archived: boolean) => call<Account>("accounts_set_archived", { id, archived }),
    removeAccount: (id: number) => call<void>("accounts_delete", { id }),
    categories: () => call<Category[]>("categories_list"),
    createCategory: (input: CategoryInput) => call<Category>("categories_create", { input }),
    updateCategory: (id: number, input: CategoryInput) => call<Category>("categories_update", { id, input }),
    removeCategory: (id: number) => call<void>("categories_delete", { id }),
    ledger: (filter: TransactionFilter) => call<Ledger>("transactions_list", { filter }),
    get: (id: number) => call<Transaction>("transactions_get", { id }),
    create: (input: TransactionInput) => call<Transaction>("transactions_create", { input }),
    update: (id: number, input: TransactionInput) => call<Transaction>("transactions_update", { id, input }),
    setSettled: (id: number, settled: boolean) => call<Transaction>("transactions_set_settled", { id, settled }),
    remove: (id: number) => call<void>("transactions_delete", { id }),
    summary: (filter: PnlFilter) => call<Summary>("finance_summary", { filter }),
    pnl: (by: "client" | "case", filter: PnlFilter) => call<PnlRow[]>("finance_pnl", { by, filter }),
    /** Abre o diálogo "Salvar" e exporta o período; null = cancelado. */
    exportBooks: (format: "xml" | "carne_leao", dateFrom: string, dateTo: string) =>
      call<ExportResult | null>("finance_export", { format, dateFrom, dateTo }),
  },
  contracts: {
    list: (filter: ContractFilter) => call<Contract[]>("contracts_list", { filter }),
    get: (id: number) => call<ContractDetail>("contracts_get", { id }),
    create: (input: ContractInput) => call<ContractDetail>("contracts_create", { input }),
    update: (id: number, input: ContractUpdate) => call<ContractDetail>("contracts_update", { id, input }),
    remove: (id: number) => call<void>("contracts_delete", { id }),
  },
  autostart: {
    get: () => call<boolean>("autostart_get"),
    set: (enabled: boolean) => call<boolean>("autostart_set", { enabled }),
  },
  documents: {
    powersInfo: (clientId: number) => call<PowersInfo>("documents_powers_info", { clientId }),
    /** Gera, copia para a área de transferência e grava os poderes no cliente. */
    powerOfAttorney: (clientId: number, input: PowerOfAttorneyInput) =>
      call<{ document: DocumentText; saved: PowerOfAttorney }>("documents_power_of_attorney", { clientId, input }),
    /** Gera e copia para a área de transferência. */
    hardship: (clientId: number) => call<DocumentText>("documents_hardship", { clientId }),
    /** Contrato de honorários completo: gera e copia. */
    contract: (contractId: number) => call<DocumentText>("documents_contract", { contractId }),
  },
  publications: {
    list: (filter: PublicationFilter) => call<Publication[]>("publications_list", { filter }),
    get: (id: number) => call<Publication>("publications_get", { id }),
    markRead: (id: number, read: boolean) => call<Publication>("publications_mark_read", { id, read }),
    status: () => call<PublicationsStatus>("publications_status"),
    createTask: (id: number, input: TaskInput) => call<Task>("publications_create_task", { id, input }),
    /** Busca no DJEN (internet). */
    fetch: (dateFrom: string, dateTo: string) => call<SyncResult>("publications_fetch", { dateFrom, dateTo }),
    open: (id: number, target: "link" | "certidao") => call<void>("publications_open", { id, target }),
  },
  maintenance: {
    /** Abre o diálogo "Salvar"; null = cancelado. */
    exportBackup: (transfer = false) => call<BackupInfo | null>("backup_export", { transfer }),
    /** Abre o diálogo "Abrir" e restaura; null = cancelado. */
    importBackup: () => call<BackupManifest | null>("backup_import"),
    localBackups: () => call<LocalBackup[]>("backups_list"),
    restoreLocal: (name: string) => call<BackupManifest>("backup_restore_local", { name }),
    reset: (demo: boolean) => call<ResetReport>("data_reset", { demo }),
    openFolder: (which: "data" | "backups") => call<void>("open_folder", { which }),
    setLogo: (dataUrl: string) => call<void>("settings_set_logo", { dataUrl }),
    clearLogo: () => call<void>("settings_clear_logo"),
  },
  lawyers: {
    /** Só ativos (para seletores); `all` inclui desativados. */
    list: (all = false) => call<Lawyer[]>("lawyers_list", { all }),
    create: (input: LawyerInput) => call<Lawyer>("lawyers_create", { input }),
    update: (id: number, input: LawyerInput) => call<Lawyer>("lawyers_update", { id, input }),
    setActive: (id: number, active: boolean) => call<Lawyer>("lawyers_set_active", { id, active }),
    remove: (id: number) => call<void>("lawyers_delete", { id }),
    copyQualification: (id: number) => call<Qualification>("lawyers_qualification_copy", { id }),
  },
  dev: {
    seed: () => call<SeedReport>("seed_demo"),
    hasData: () => call<boolean>("has_data"),
  },
};
