<script lang="ts">
  import { api } from "../api";
  import { formatCaseNumber } from "../documents";
  import Picker, { type PickerItem } from "./Picker.svelte";

  let {
    value = $bindable(null),
    selectedLabel = "",
    clientId = null,
    id,
    onpick,
  }: {
    value: number | null;
    selectedLabel?: string;
    /** Restringe aos processos deste cliente. */
    clientId?: number | null;
    id?: string;
    onpick?: (item: (PickerItem & { clientId?: number; clientName?: string }) | null) => void;
  } = $props();

  const search = async (q: string) =>
    (await api.cases.list({ query: q, client_id: clientId })).map((k) => ({
      id: k.id,
      label: k.number ? formatCaseNumber(k.number) : `Sem número · ${k.area}`,
      hint: k.client_name,
      clientId: k.client_id,
      clientName: k.client_name,
    }));
</script>

<Picker bind:value {selectedLabel} {search} {id} clearable onpick={(it) => onpick?.(it as never)}
  placeholder="Nº CNJ ou nome do cliente…" empty="Nenhum processo encontrado." />
