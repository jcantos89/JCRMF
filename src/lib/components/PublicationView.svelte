<script lang="ts">
  // "Ver publicação": texto completo guardado localmente + links do tribunal/certidão (internet).
  import { api, errorMessage, type Publication } from "../api";
  import { formatCaseNumber } from "../documents";
  import { formatDate, formatDateTime } from "../format";
  import { router } from "../router.svelte";
  import { toast } from "../toast.svelte";
  import Badge from "./Badge.svelte";
  import CaseForm from "./CaseForm.svelte";
  import Icon from "./Icon.svelte";
  import SlideOver from "./SlideOver.svelte";

  let {
    open = $bindable(false),
    pub = null,
    ontask,
    onchanged,
  }: {
    open: boolean;
    pub?: Publication | null;
    ontask?: (p: Publication) => void;
    onchanged?: (p: Publication) => void;
  } = $props();

  async function openDoc(target: "link" | "certidao") {
    if (!pub) return;
    try {
      await api.publications.open(pub.id, target);
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }

  async function copy() {
    if (!pub) return;
    const head = [
      `${pub.court ?? ""}${pub.organ ? ` — ${pub.organ}` : ""}`,
      pub.case_number ? `Processo ${formatCaseNumber(pub.case_number)}` : "",
      `Disponibilizada no DJEN em ${formatDate(pub.date)}`,
    ].filter(Boolean).join("\n");
    try {
      await api.copyText(`${head}\n\n${pub.text}`);
      toast("Texto copiado.");
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }

  async function toggleRead() {
    if (!pub) return;
    try {
      const p = await api.publications.markRead(pub.id, !pub.read_at);
      onchanged?.(p);
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }

  // Processo da publicação ainda não cadastrado → cadastra (e o cliente, se preciso) a partir dela.
  let caseOpen = $state(false);
  const casePreset = $derived(
    pub
      ? {
          number: pub.case_number,
          court: [pub.court, pub.organ].filter(Boolean).join(" — ") || null,
          notes: `Cadastrado a partir da publicação no DJEN de ${formatDate(pub.date)}${pub.class_name ? ` (${pub.class_name})` : ""}.`,
        }
      : null,
  );
  async function caseSaved() {
    if (!pub) return;
    try {
      onchanged?.(await api.publications.get(pub.id));
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }

  function go(section: "processos" | "clientes", id: number) {
    open = false;
    router.go(section, id);
  }
</script>

<SlideOver bind:open title="Publicação" wide>
  {#if pub}
    <div class="meta">
      <div class="tags">
        {#if pub.court}<Badge label={pub.court} tone="slate" />{/if}
        {#if pub.kind}<Badge label={pub.kind} tone="blue" />{/if}
        {#if pub.doc_type}<Badge label={pub.doc_type} tone="gray" />{/if}
        {#if pub.task_id}<Badge label={`Tarefa ${pub.task_status ?? "criada"}`} tone="green" />{/if}
      </div>
      <dl>
        <dt>Disponibilização</dt><dd>{formatDate(pub.date)}</dd>
        {#if pub.organ}<dt>Órgão</dt><dd>{pub.organ}</dd>{/if}
        {#if pub.case_number}
          <dt>Processo</dt>
          <dd>
            {#if pub.case_id}
              <a href={`#/processos/${pub.case_id}`} onclick={(e) => { e.preventDefault(); go("processos", pub!.case_id!); }}>{formatCaseNumber(pub.case_number)}</a>
            {:else}
              {formatCaseNumber(pub.case_number)} <span class="muted">(não cadastrado)</span>
              <button type="button" class="add-link" onclick={() => (caseOpen = true)}>Cadastrar processo</button>
            {/if}
            {#if pub.class_name}<span class="muted"> · {pub.class_name}</span>{/if}
          </dd>
        {/if}
        {#if pub.client_id}
          <dt>Cliente</dt>
          <dd><a href={`#/clientes/${pub.client_id}`} onclick={(e) => { e.preventDefault(); go("clientes", pub!.client_id!); }}>{pub.client_name}</a></dd>
        {/if}
        {#if pub.parties.length}<dt>Partes</dt><dd>{pub.parties.join("; ")}</dd>{/if}
        <dt>Advogados</dt><dd>{pub.lawyers.join(", ")}</dd>
      </dl>
    </div>
    <article class="text">{pub.text || "Publicação sem texto."}</article>
    <p class="muted small">Baixada do DJEN em {formatDateTime(pub.fetched_at)} · nº {pub.djen_id}. O texto fica salvo no computador e pode ser lido sem internet.</p>
  {/if}
  {#snippet footer()}
    {#if pub}
      <button type="button" class="ghost" onclick={toggleRead}>{pub.read_at ? "Marcar como não lida" : "Marcar como lida"}</button>
      <span class="spacer"></span>
      <button type="button" onclick={copy}><Icon name="copy" size={15} />Copiar</button>
      {#if pub.link}<button type="button" onclick={() => openDoc("link")} title="Abre no navegador (internet)"><Icon name="external" size={15} />No tribunal</button>{/if}
      {#if pub.hash}<button type="button" onclick={() => openDoc("certidao")} title="Certidão de publicação do DJEN (internet)"><Icon name="external" size={15} />Certidão</button>{/if}
      {#if pub.case_number && !pub.case_id}
        <button type="button" onclick={() => (caseOpen = true)} title="Cadastra o processo (e o cliente, se ainda não tiver cadastro)">
          <Icon name="scale" size={15} />Cadastrar processo
        </button>
      {/if}
      {#if !pub.task_id || !pub.task_status}
        <button type="button" class="primary" onclick={() => ontask?.(pub!)}>Transformar em tarefa</button>
      {/if}
    {/if}
  {/snippet}
</SlideOver>

<CaseForm bind:open={caseOpen} preset={casePreset} parties={pub?.parties ?? []} onsaved={caseSaved} />

<style>
  .meta { display: grid; gap: 0.6rem; }
  .tags { display: flex; flex-wrap: wrap; gap: 0.35rem; }
  dl { display: grid; grid-template-columns: 8.5rem minmax(0, 1fr); gap: 0.3rem 0.75rem; margin: 0; font-size: 0.9rem; }
  dt { color: var(--text-muted); }
  dd { margin: 0; overflow-wrap: anywhere; }
  .text {
    white-space: pre-wrap; overflow-wrap: anywhere; line-height: 1.55; font-size: 0.95rem;
    background: var(--surface-2); border-radius: var(--radius); padding: 0.9rem 1rem; user-select: text;
  }
  .small { font-size: 0.8rem; margin: 0; }
  .spacer { flex: 1; }
</style>
