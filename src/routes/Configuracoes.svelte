<script lang="ts">
  import { untrack } from "svelte";
  import { api, errorMessage, type AppInfo, type BackupManifest, type LocalBackup } from "../lib/api";
  import Icon from "../lib/components/Icon.svelte";
  import { confirmDestructive } from "../lib/confirm.svelte";
  import { daysBetween, formatBytes, formatDate, formatDateTime, todayISO } from "../lib/format";
  import { LOGO_TYPES, logoFromFile } from "../lib/image";
  import { toast } from "../lib/toast.svelte";
  import { applyAccent, reloadWithMessage, ui } from "../lib/ui.svelte";

  let firmName = $state("");
  let accent = $state("#1f6feb");
  let defaultOab = $state("");
  let lastBackup = $state<string | null>(null);
  let info = $state<AppInfo | null>(null);
  let locals = $state<LocalBackup[]>([]);
  let saving = $state(false);
  let nameError = $state("");
  let hasData = $state(true);
  /** Operação longa em andamento (desabilita os botões). */
  let busy = $state<string | null>(null);
  let fileInput = $state<HTMLInputElement>();

  const PRESETS = ["#1f6feb", "#0f766e", "#7c3aed", "#b45309", "#be123c", "#334155"];

  async function load() {
    try {
      const s = await api.settings.get();
      firmName = s.firm_name ?? "";
      accent = s.accent_color ?? "#1f6feb";
      defaultOab = s.default_oab ?? "";
      lastBackup = s.last_backup_at ?? null;
      [info, hasData, locals] = await Promise.all([api.appInfo(), api.dev.hasData(), api.maintenance.localBackups()]);
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }
  $effect(() => {
    void ui.dataVersion;
    untrack(load);
  });

  async function save(e: SubmitEvent) {
    e.preventDefault();
    nameError = firmName.trim() ? "" : "Informe o nome do escritório.";
    if (nameError) return;
    saving = true;
    try {
      await api.settings.set("firm_name", firmName);
      await api.settings.set("accent_color", accent);
      await api.settings.set("default_oab", defaultOab);
      ui.firmName = firmName.trim();
      applyAccent(accent);
      toast("Configurações salvas.");
    } catch (err) {
      toast(errorMessage(err), "error");
    } finally {
      saving = false;
    }
  }

  // ---- logo
  async function pickLogo(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
    if (!file) return;
    try {
      const url = await logoFromFile(file);
      await api.maintenance.setLogo(url);
      ui.logo = url;
      toast("Logo atualizado.");
    } catch (err) {
      toast(err instanceof Error ? err.message : errorMessage(err), "error");
    }
  }

  async function removeLogo() {
    try {
      await api.maintenance.clearLogo();
      ui.logo = null;
      toast("Logo removido.");
    } catch (err) {
      toast(errorMessage(err), "error");
    }
  }

  // ---- backup
  async function run<T>(label: string, fn: () => Promise<T>): Promise<T | undefined> {
    busy = label;
    try {
      return await fn();
    } catch (err) {
      toast(errorMessage(err), "error");
      return undefined;
    } finally {
      busy = null;
    }
  }

  const summary = (m: BackupManifest) =>
    `${m.counts.clients} clientes, ${m.counts.cases} processos e ${m.counts.transactions} lançamentos`;

  async function exportBackup() {
    const r = await run("export", () => api.maintenance.exportBackup());
    if (r) {
      lastBackup = r.manifest.created_at;
      toast(`Backup salvo: ${r.file_name} (${formatBytes(r.size)}).`, "success", 5000);
    }
  }

  const RESTORE_MSG =
    "Todos os dados atuais serão substituídos pelos do backup. Antes disso, uma cópia de segurança dos dados atuais é salva automaticamente.";

  async function importBackup() {
    if (!(await confirmDestructive("Restaurar um backup?", RESTORE_MSG, "Escolher arquivo…"))) return;
    const m = await run("import", () => api.maintenance.importBackup());
    if (m) reloadWithMessage(`Backup de ${formatDateTime(m.created_at)} restaurado: ${summary(m)}.`);
  }

  async function restoreLocal(b: LocalBackup) {
    if (!(await confirmDestructive(`Restaurar a cópia de ${formatDateTime(b.modified)}?`, RESTORE_MSG, "Restaurar"))) return;
    const m = await run(`local:${b.name}`, () => api.maintenance.restoreLocal(b.name));
    if (m) reloadWithMessage(`Cópia de ${formatDateTime(m.created_at)} restaurada: ${summary(m)}.`);
  }

  function localLabel(b: LocalBackup): string {
    if (b.kind === "auto") return "Cópia automática diária";
    if (b.name.startsWith("antes-de-restaurar")) return "Antes de restaurar um backup";
    if (b.name.startsWith("antes-de-limpar")) return "Antes de apagar os dados";
    return "Cópia de segurança";
  }

  const backupAge = $derived(lastBackup ? daysBetween(lastBackup.slice(0, 10), todayISO()) : null);

  // ---- dados
  async function seed() {
    const r = await run("seed", () => api.dev.seed());
    if (r) reloadWithMessage(`Dados de exemplo carregados: ${r.clients} clientes, ${r.cases} processos, ${r.tasks} tarefas, ${r.transactions} lançamentos.`);
  }

  async function reset(demo: boolean) {
    const ok = demo
      ? await confirmDestructive(
          "Recomeçar com dados de exemplo?",
          "Todos os clientes, processos, tarefas e lançamentos serão apagados e substituídos pelos dados de exemplo. As configurações do escritório são mantidas e uma cópia de segurança é salva antes.",
          "Recomeçar",
        )
      : await confirmDestructive(
          "Apagar todos os dados?",
          "Todos os clientes, processos, tarefas e lançamentos serão apagados. As configurações do escritório são mantidas e uma cópia de segurança é salva antes — você pode restaurá-la nesta tela.",
          "Apagar tudo",
        );
    if (!ok) return;
    const r = await run(demo ? "demo" : "wipe", () => api.maintenance.reset(demo));
    if (!r) return;
    const copy = r.safety_copy ? " Uma cópia de segurança foi salva em Configurações → Backup." : "";
    reloadWithMessage((demo ? "Dados de exemplo carregados." : "Todos os dados foram apagados.") + copy);
  }

  async function openFolder(which: "data" | "backups") {
    try {
      await api.maintenance.openFolder(which);
    } catch (err) {
      toast(errorMessage(err), "error");
    }
  }
</script>

<div class="page">
  <form onsubmit={save}>
    <div class="page-head">
      <div>
        <h1>Configurações</h1>
        <p class="muted">Dados do escritório, backup e preferências do aplicativo.</p>
      </div>
      <button class="primary" type="submit" disabled={saving}>{saving ? "Salvando…" : "Salvar"}</button>
    </div>

    <section class="card form">
      <h2>Escritório</h2>
      <label>
        Nome do escritório
        <input bind:value={firmName} maxlength="120" aria-invalid={!!nameError} />
        {#if nameError}<span class="err">{nameError}</span>{/if}
      </label>
      <label>
        OAB padrão
        <input bind:value={defaultOab} placeholder="Ex.: SP 123.456" maxlength="20" />
        <span class="hint">Usada como sugestão ao cadastrar advogados.</span>
      </label>
      <fieldset>
        <legend>Logo</legend>
        <div class="logo-row">
          <div class="logo-preview" aria-hidden="true">
            {#if ui.logo}<img src={ui.logo} alt="" />{:else}<Icon name="scale" size={22} />{/if}
          </div>
          <div class="logo-actions">
            <button type="button" onclick={() => fileInput?.click()}>{ui.logo ? "Trocar imagem…" : "Escolher imagem…"}</button>
            {#if ui.logo}<button type="button" class="ghost danger" onclick={removeLogo}>Remover</button>{/if}
            <span class="hint muted">PNG, JPEG ou WebP. Aparece no menu lateral; é reduzido para 256 px.</span>
          </div>
          <input bind:this={fileInput} type="file" accept={LOGO_TYPES.join(",")} onchange={pickLogo} hidden />
        </div>
        <span class="hint muted">O logo é salvo na hora; os demais campos, com <strong>Salvar</strong>.</span>
      </fieldset>
      <fieldset>
        <legend>Cor de destaque</legend>
        <div class="swatches">
          {#each PRESETS as c (c)}
            <button type="button" class={["swatch", { sel: accent === c }]} style:background={c}
              aria-label={`Cor ${c}`} aria-pressed={accent === c}
              onclick={() => { accent = c; applyAccent(c); }}></button>
          {/each}
          <input type="color" bind:value={accent} oninput={() => applyAccent(accent)} aria-label="Cor personalizada" />
        </div>
      </fieldset>
    </section>
  </form>

  <section class="card form" aria-labelledby="bk-title">
    <h2 id="bk-title">Backup</h2>
    <p class="muted intro">
      Seus dados ficam somente neste computador. Faça backups com frequência e guarde-os fora dele
      (pendrive, HD externo ou outro computador).
    </p>
    <div class="status">
      {#if lastBackup}
        <span class={{ warn: backupAge != null && backupAge > 7 }}>
          {#if backupAge != null && backupAge > 7}<Icon name="alert" size={14} />{/if}
          Último backup feito por você: {formatDate(lastBackup)}{backupAge === 0 ? " (hoje)" : backupAge === 1 ? " (ontem)" : ` (há ${backupAge} dias)`}.
        </span>
      {:else if hasData}
        <span class="warn"><Icon name="alert" size={14} /> Você ainda não fez nenhum backup.</span>
      {:else}
        <span class="muted">Ainda não há dados para guardar.</span>
      {/if}
    </div>
    <div class="actions">
      <button onclick={exportBackup} disabled={!!busy}>{busy === "export" ? "Salvando…" : "Fazer backup…"}</button>
      <button onclick={importBackup} disabled={!!busy}>{busy === "import" ? "Restaurando…" : "Restaurar de um arquivo…"}</button>
    </div>

    <div class="locals">
      <div class="locals-head">
        <h3>Cópias de segurança neste computador</h3>
        <button class="ghost link" onclick={() => openFolder("backups")}>Abrir pasta</button>
      </div>
      <p class="muted small">
        Uma cópia é feita automaticamente por dia ao abrir o app (guardamos 7), e outra antes de restaurar ou apagar
        dados (guardamos 10). Elas protegem contra erros, mas não contra perda do computador.
      </p>
      {#if locals.length === 0}
        <p class="muted small none">Nenhuma cópia ainda.</p>
      {:else}
        <ul>
          {#each locals as b (b.name)}
            <li>
              <div class="grow">
                <span>{localLabel(b)}</span>
                <span class="muted small">{formatDateTime(b.modified)} · {formatBytes(b.size)}</span>
              </div>
              <button onclick={() => restoreLocal(b)} disabled={!!busy}>
                {busy === `local:${b.name}` ? "Restaurando…" : "Restaurar"}
              </button>
            </li>
          {/each}
        </ul>
      {/if}
    </div>
  </section>

  <section class="card form" aria-labelledby="data-title">
    <h2 id="data-title">Dados</h2>
    {#if info}
      <dl>
        <dt>Pasta de dados</dt>
        <dd><code>{info.data_dir}</code></dd>
        <dt>Versão</dt>
        <dd>{info.version} · esquema v{info.schema_version}</dd>
      </dl>
    {/if}
    <div class="actions"><button onclick={() => openFolder("data")}>Abrir pasta de dados</button></div>

    {#if !hasData}
      <div class="row">
        <div>
          <strong>Dados de demonstração</strong>
          <p class="muted small">10 clientes, 12 processos, 15 tarefas e um ano de lançamentos fictícios para explorar o app.</p>
        </div>
        <button onclick={seed} disabled={!!busy}>{busy === "seed" ? "Carregando…" : "Carregar exemplos"}</button>
      </div>
    {/if}
  </section>

  {#if hasData}
  <section class="card form danger-zone" aria-labelledby="dz-title">
    <h2 id="dz-title">Zona de perigo</h2>
    <div class="row">
      <div>
        <strong>Recomeçar com dados de exemplo</strong>
        <p class="muted small">Apaga tudo e carrega os exemplos. Útil para treinar a equipe.</p>
      </div>
      <button onclick={() => reset(true)} disabled={!!busy}>{busy === "demo" ? "Carregando…" : "Recomeçar…"}</button>
    </div>
    <div class="row">
      <div>
        <strong>Apagar todos os dados</strong>
        <p class="muted small">Remove clientes, processos, tarefas e lançamentos. Mantém as configurações do escritório.</p>
      </div>
      <button class="danger-btn" onclick={() => reset(false)} disabled={!!busy}>{busy === "wipe" ? "Apagando…" : "Apagar tudo…"}</button>
    </div>
  </section>
  {/if}
</div>

<style>
  .form { display: grid; gap: 1rem; max-width: 720px; margin-bottom: 1rem; }
  fieldset { border: none; padding: 0; margin: 0; display: grid; gap: 0.4rem; }
  legend { font-size: 0.9rem; font-weight: 500; margin-bottom: 0.4rem; }
  .swatches { display: flex; gap: 0.5rem; align-items: center; }
  .swatch { width: 30px; height: 30px; padding: 0; border-radius: 50%; border: 2px solid transparent; }
  .swatch.sel { box-shadow: 0 0 0 2px var(--surface), 0 0 0 4px var(--text); }
  input[type="color"] { width: 44px; height: 32px; padding: 2px; }
  .logo-row { display: flex; gap: 1rem; align-items: center; }
  .logo-preview { width: 64px; height: 64px; border-radius: 12px; border: 1px solid var(--border); display: grid; place-items: center; background: var(--surface-2); color: var(--accent); flex: none; overflow: hidden; }
  .logo-preview img { width: 100%; height: 100%; object-fit: contain; }
  .logo-actions { display: flex; gap: 0.5rem; align-items: center; flex-wrap: wrap; }
  .logo-actions .hint { flex-basis: 100%; font-size: 0.82rem; }
  .hint { font-size: 0.82rem; }
  .danger { color: var(--danger); }
  .intro { margin: -0.4rem 0 0; }
  .status { font-size: 0.9rem; }
  .status .warn { color: var(--warning); font-weight: 600; display: inline-flex; gap: 0.35rem; align-items: center; }
  .actions { display: flex; gap: 0.6rem; flex-wrap: wrap; }
  .locals { border-top: 1px solid var(--border); padding-top: 0.9rem; display: grid; gap: 0.5rem; }
  .locals-head { display: flex; justify-content: space-between; align-items: center; }
  h3 { font-size: 0.95rem; margin: 0; }
  .link { color: var(--accent); font-size: 0.85rem; padding: 0.15rem 0.4rem; }
  .small { font-size: 0.85rem; margin: 0; }
  .none { padding: 0.3rem 0; }
  ul { list-style: none; margin: 0; padding: 0; }
  li { display: flex; align-items: center; gap: 1rem; padding: 0.5rem 0; border-bottom: 1px solid var(--border); }
  li:last-child { border-bottom: none; }
  .grow { flex: 1; display: grid; }
  li button { font-size: 0.85rem; padding: 0.3rem 0.7rem; }
  dl { display: grid; grid-template-columns: max-content 1fr; gap: 0.3rem 1rem; margin: 0; font-size: 0.9rem; }
  dt { color: var(--text-muted); }
  dd { margin: 0; word-break: break-all; }
  .row { display: flex; gap: 1rem; align-items: center; justify-content: space-between; padding-top: 0.8rem; border-top: 1px solid var(--border); }
  .row p { margin: 0.2rem 0 0; }
  .row button { flex: none; white-space: nowrap; }
  .danger-zone { border-color: color-mix(in srgb, var(--danger) 45%, var(--border)); }
  .danger-zone h2 { color: var(--danger); }
  .danger-zone .row:first-of-type { border-top: none; padding-top: 0; }
  .danger-btn { color: var(--danger); border-color: color-mix(in srgb, var(--danger) 50%, var(--border)); }
</style>
