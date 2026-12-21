<script lang="ts">
  // Campo de valor em reais. Digita-se só números (estilo caixa registradora):
  // "123456" → "1.234,56". O valor ligado é em centavos (ou null).
  import { centsFromDigits, formatAmountInput } from "../format";

  let { value = $bindable(null), id, ...rest }: { value: number | null; id?: string; [k: string]: unknown } = $props();
</script>

<div class="money">
  <span aria-hidden="true">R$</span>
  <input
    {id}
    {...rest}
    value={formatAmountInput(value)}
    oninput={(e) => {
      value = centsFromDigits(e.currentTarget.value);
      e.currentTarget.value = formatAmountInput(value);
    }}
    inputmode="numeric"
    placeholder="0,00"
    autocomplete="off"
  />
</div>

<style>
  .money { position: relative; }
  span { position: absolute; left: 0.65rem; top: 50%; transform: translateY(-50%); color: var(--text-muted); font-size: 0.9rem; pointer-events: none; }
  input { padding-left: 2.1rem; text-align: right; font-variant-numeric: tabular-nums; }
</style>
