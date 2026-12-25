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
    margin-top: 14px;
    padding: 11px 12px;
    border-radius: 12px;
    border: 1px solid var(--surface-border);
    background: var(--field);
    color: var(--text);
    font: inherit;
    outline: none;
  }
  .select:focus {
    border-color: #6b8bff;
    box-shadow: 0 0 0 3px rgba(107, 139, 255, 0.18);
  }
</style>
