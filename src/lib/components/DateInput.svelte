<script lang="ts">
  // Campo de data em DD/MM/AAAA. O valor ligado (`value`) é sempre ISO "YYYY-MM-DD" ou "".
  import { formatDate, maskDateBR, parseDateBR, todayISO } from "../format";

  let {
    value = $bindable(""),
    error = $bindable(""),
    id,
    required = false,
    ...rest
  }: { value: string; error?: string; id?: string; required?: boolean; [k: string]: unknown } = $props();

  let text = $state(formatDate(value));
  let emitted = value;

  // Valor alterado de fora (ex.: formulário reiniciado) → atualiza o texto.
  $effect(() => {
    if (value !== emitted) {
      emitted = value;
      text = formatDate(value);
      error = "";
    }
  });

  function commit(raw: string) {
    text = maskDateBR(raw);
    let iso = "";
    if (text.length === 10) {
      iso = parseDateBR(text) ?? "";
      error = iso ? "" : "Data inválida.";
    } else {
      error = text ? "Data incompleta (DD/MM/AAAA)." : required ? "Informe a data." : "";
    }
    emitted = iso;
    value = iso;
  }

  function onkeydown(e: KeyboardEvent) {
    // "h" preenche hoje — atalho rápido para quem digita muito
    if (e.key.toLowerCase() === "h" && !e.ctrlKey && !e.metaKey && !e.altKey) {
      e.preventDefault();
      commit(formatDate(todayISO()));
    }
  }
</script>

<input
  {id}
  {...rest}
  value={text}
  oninput={(e) => { commit(e.currentTarget.value); e.currentTarget.value = text; }}
  {onkeydown}
  inputmode="numeric"
  placeholder="DD/MM/AAAA"
  maxlength="10"
  autocomplete="off"
  aria-invalid={!!error}
  title="Digite a data ou pressione H para hoje"
/>
