<script lang="ts">
  export let value: number;
  export let min: number;
  export let max: number;
  export let step: number;
  export let onInput: (value: number) => void;
</script>

<input
  type="range"
  {min}
  {max}
  {step}
  {value}
  on:input={(event) => onInput(Number(event.currentTarget.value))}
/>

<style>
  input {
    width: 100%;
    margin-top: var(--space-lg);
    accent-color: var(--accent);
  }
</style>
