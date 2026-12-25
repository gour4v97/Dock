<script lang="ts" generics="T extends string">
  export let options: { value: T; label: string }[];
  export let value: T;
  export let onChange: (value: T) => void;
</script>

<select class="select" {value} on:change={(event) => onChange(event.currentTarget.value as T)}>
  {#each options as option (option.value)}
    <option value={option.value}>{option.label}</option>
  {/each}
</select>

<style>
  .select {
    width: 100%;
    margin-top: var(--space-lg);
    padding: var(--space-lg) var(--space-lg);
    border-radius: var(--radius-lg);
    border: 1px solid var(--surface-border);
    background: var(--field);
    color: var(--text);
    font: inherit;
  }
</style>
