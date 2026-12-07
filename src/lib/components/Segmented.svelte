<script lang="ts" generics="T extends string | boolean">
  // A row of joined buttons, one of which is active - Settings' stand-in for
  // checkboxes and radio groups, so its controls read like the rest of the
  // square, monospace UI. Defaults to an On/Off pair for boolean settings.
  export let value: T;
  export let onChange: (value: T) => void;
  export let options: { value: T; label: string }[] = [
    { value: true as T, label: 'On' },
    { value: false as T, label: 'Off' },
  ];
  export let label: string;
  export let disabled = false;
</script>

<div class="segmented" class:disabled role="radiogroup" aria-label={label}>
  {#each options as option (option.value)}
    <button
      type="button"
      role="radio"
      aria-checked={value === option.value}
      class:active={value === option.value}
      {disabled}
      on:click={() => {
        if (value !== option.value) onChange(option.value);
      }}
    >
      {option.label}
    </button>
  {/each}
</div>

<style>
  .segmented {
    display: flex;
    flex-shrink: 0;
    border: 1px solid var(--border);
  }

  .segmented.disabled {
    opacity: 0.5;
  }

  button {
    height: 24px;
    border: 0;
    background: transparent;
    color: var(--muted);
    font-size: 0.8rem;
    padding: 0 0.6rem;
  }

  button + button {
    border-left: 1px solid var(--border);
  }

  button:hover:not(:disabled) {
    color: var(--text);
  }

  button:disabled {
    cursor: default;
  }

  button.active {
    background: var(--panel-2);
    color: var(--accent);
  }
</style>
