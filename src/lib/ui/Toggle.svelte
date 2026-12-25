<script lang="ts">
  export let checked: boolean;
  export let disabled = false;
  export let onChange: (checked: boolean) => void;
</script>

<label class="switch">
  <input
    type="checkbox"
    {checked}
    {disabled}
    on:change={(event) => onChange(event.currentTarget.checked)}
  />
  <span class="track"></span>
</label>

<style>
  .switch {
    position: relative;
    width: 46px;
    height: 28px;
    flex: none;
  }
  input {
    position: absolute;
    opacity: 0;
    inset: 0;
    cursor: pointer;
  }
  .track {
    position: absolute;
    inset: 0;
    border-radius: var(--radius-full);
    background: var(--track);
    transition: background var(--motion-base);
  }
  .track::after {
    content: '';
    position: absolute;
    top: 3px;
    left: 3px;
    width: 22px;
    height: 22px;
    border-radius: 50%;
    background: #fff;
    transition: transform var(--motion-base);
  }
  input:focus-visible + .track {
    outline: var(--focus-ring);
    outline-offset: var(--focus-offset);
  }
  input:checked + .track {
    background: var(--accent);
  }
  input:checked + .track::after {
    transform: translateX(18px);
  }

  @media (forced-colors: active) {
    .track {
      border: 1px solid CanvasText;
      box-sizing: border-box;
    }
    .track::after {
      top: 2px;
      left: 2px;
      background: CanvasText;
    }
    input:checked + .track::after {
      background: HighlightText;
    }
  }
</style>
