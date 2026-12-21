<script lang="ts">
  import { api, errorMessage, type AppInfo } from "../lib/api";
  import { toast } from "../lib/toast.svelte";
  import { applyAccent, ui } from "../lib/ui.svelte";

  let firmName = $state("");
  let accent = $state("#1f6feb");
  let defaultOab = $state("");
  let info = $state<AppInfo | null>(null);
  let saving = $state(false);
  let nameError = $state("");
  let hasData = $state(true);
  let seeding = $state(false);

  async function seed() {
    seeding = true;
    try {
      const r = await api.dev.seed();
      toast(`Dados de exemplo carregados: ${r.clients} clientes, ${r.cases} processos, ${r.tasks} tarefas, ${r.transactions} lançamentos.`);
      hasData = true;
    } catch (e) {
      toast(errorMessage(e), "error");
    } finally {
      seeding = false;
    }
  }

  const PRESETS = ["#1f6feb", "#0f766e", "#7c3aed", "#b45309", "#be123c", "#334155"];

  async function load() {
    try {
      const s = await api.settings.get();
      firmName = s.firm_name ?? "";
      accent = s.accent_color ?? "#1f6feb";
      defaultOab = s.default_oab ?? "";
      info = await api.appInfo();
      hasData = await api.dev.hasData();
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }
  load();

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
</script>

<div class="page">
  <form onsubmit={save}>
    <div class="page-head">
      <div>
        <h1>Configurações</h1>
        <p class="muted">Dados do escritório e preferências do aplicativo.</p>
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

  <section class="card form">
    <h2>Dados e backup</h2>
    <p class="muted">Seus dados ficam somente neste computador. Exportação/importação de backup chega na Fase 7.</p>
    <div class="demo">
      <div>
        <strong>Dados de demonstração</strong>
        <p class="muted">10 clientes, 12 processos, 15 tarefas e um ano de lançamentos fictícios para explorar o app.
          Disponível apenas com o banco vazio.</p>
      </div>
      <button onclick={seed} disabled={hasData || seeding}>{seeding ? "Carregando…" : "Carregar exemplos"}</button>
    </div>
    {#if info}
      <dl>
        <dt>Pasta de dados</dt><dd><code>{info.data_dir}</code></dd>
        <dt>Versão</dt><dd>{info.version} · esquema v{info.schema_version}</dd>
      </dl>
    {/if}
  </section>
</div>

<style>
  .form { display: grid; gap: 1rem; max-width: 640px; margin-bottom: 1rem; }
  fieldset { border: none; padding: 0; margin: 0; display: grid; gap: 0.4rem; }
  legend { font-size: 0.9rem; font-weight: 500; margin-bottom: 0.4rem; }
  .swatches { display: flex; gap: 0.5rem; align-items: center; }
  .swatch { width: 30px; height: 30px; padding: 0; border-radius: 50%; border: 2px solid transparent; }
  .swatch.sel { box-shadow: 0 0 0 2px var(--surface), 0 0 0 4px var(--text); }
  input[type="color"] { width: 44px; height: 32px; padding: 2px; }
  .demo { display: flex; gap: 1rem; align-items: center; justify-content: space-between; padding: 0.75rem 0; border-top: 1px solid var(--border); border-bottom: 1px solid var(--border); }
  .demo p { margin: 0.2rem 0 0; font-size: 0.9rem; }
  dl { display: grid; grid-template-columns: max-content 1fr; gap: 0.3rem 1rem; margin: 0; font-size: 0.9rem; }
  dt { color: var(--text-muted); }
  dd { margin: 0; word-break: break-all; }
</style>
