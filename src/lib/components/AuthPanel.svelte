<script lang="ts">
  import { signInWithPassword, signUp } from '../stores/authStore';

  let mode: 'signIn' | 'signUp' = 'signIn';
  let email = '';
  let password = '';
  let busy = false;
  let error = '';
  let notice = '';

  const submit = async () => {
    if (!email.trim() || !password) return;
    busy = true;
    error = '';
    notice = '';
    try {
      if (mode === 'signIn') {
        await signInWithPassword(email.trim(), password);
      } else {
        await signUp(email.trim(), password);
        notice = 'Account created. Check your email to confirm, then sign in.';
        mode = 'signIn';
      }
      password = '';
    } catch (err) {
      error = err instanceof Error ? err.message : 'Something went wrong';
    } finally {
      busy = false;
    }
  };
</script>

<div class="auth-panel">
  <div class="tabs">
    <button class="tab" class:active={mode === 'signIn'} on:click={() => (mode = 'signIn')}>Sign in</button>
    <button class="tab" class:active={mode === 'signUp'} on:click={() => (mode = 'signUp')}>Create account</button>
  </div>

  <form class="form" on:submit|preventDefault={submit}>
    <input class="input" type="email" placeholder="Email" bind:value={email} autocomplete="email" required />
    <input
      class="input"
      type="password"
      placeholder="Password"
      bind:value={password}
      autocomplete={mode === 'signIn' ? 'current-password' : 'new-password'}
      minlength="6"
      required
    />
    <button class="btn primary" type="submit" disabled={busy || !email.trim() || !password}>
      {#if busy}
        Working…
      {:else if mode === 'signIn'}
        Sign in
      {:else}
        Create account
      {/if}
    </button>
  </form>

  {#if notice}<p class="notice">{notice}</p>{/if}
  {#if error}<p class="error">{error}</p>{/if}
</div>

<style>
  .auth-panel {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
  }

  /* Same joined look as Settings' segmented controls. */
  .tabs {
    display: flex;
    align-self: flex-start;
    border: 1px solid var(--border);
  }

  .tab {
    height: 24px;
    border: 0;
    background: transparent;
    color: var(--muted);
    font-size: 0.8rem;
    padding: 0 0.6rem;
    cursor: pointer;
  }

  .tab + .tab {
    border-left: 1px solid var(--border);
  }

  .tab:hover {
    color: var(--text);
  }

  .tab.active {
    background: var(--panel-2);
    color: var(--accent);
  }

  .form {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
  }

  .input {
    height: 26px;
    font-size: 0.8rem;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--panel-2);
    color: var(--text);
    padding: 0 0.5rem;
  }

  .btn {
    align-self: flex-end;
    height: 26px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--panel-2);
    color: var(--text);
    font-size: 0.8rem;
    padding: 0 0.7rem;
    cursor: pointer;
  }

  .btn.primary {
    color: var(--accent);
  }

  .btn:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .notice {
    margin: 0;
    font-size: 0.8rem;
    color: var(--muted);
  }

  .error {
    margin: 0;
    font-size: 0.8rem;
    color: #ef4444;
  }
</style>
