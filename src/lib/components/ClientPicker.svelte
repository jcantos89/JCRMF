<script lang="ts">
  import { api } from "../api";
  import { formatDoc } from "../documents";
  import Picker, { type PickerItem } from "./Picker.svelte";

  let {
    value = $bindable(null),
    selectedName = "",
    id,
    invalid = false,
    clearable = false,
    onpick,
  }: {
    value: number | null;
    selectedName?: string;
    id?: string;
    invalid?: boolean;
    clearable?: boolean;
    onpick?: (item: PickerItem | null) => void;
  } = $props();

  const search = async (q: string): Promise<PickerItem[]> =>
    (await api.clients.list({ query: q })).map((c) => ({ id: c.id, label: c.name, hint: formatDoc(c.cpf_cnpj) }));
</script>

<Picker bind:value selectedLabel={selectedName} {search} {id} {invalid} {clearable} {onpick}
  placeholder="Digite para buscar o cliente…" empty="Nenhum cliente encontrado." />
