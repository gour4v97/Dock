<script lang="ts">
  import Select from '../../../lib/ui/Select.svelte';
  import { monitorOptions } from '../state/app';

  export let value: string;
  export let onChange: (monitorKey: string) => void;

  $: connected = $monitorOptions.map(({ key, label }) => ({ value: key, label }));
  $: options = connected.some((option) => option.value === value)
    ? connected
    : [...connected, { value, label: `${value} (disconnected — using primary)` }];
</script>

<Select {options} {value} {onChange} />
