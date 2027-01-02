<script lang="ts">
  import About from './About.svelte';
  import Grammar from './Grammar.svelte';
  import Memory from './Memory.svelte';
  import Read from './Read.svelte';
  import Cards from './Cards.svelte';
  import Words from './Words.svelte';
  import NewWordsSwitch from './NewWordsSwitch.svelte';
  import Settings from './Settings.svelte';
  import Icon, { type IconName } from './Icon.svelte';
  import PlacePicker from './PlacePicker.svelte';
  import NewVersion from './NewVersion.svelte';
  import { outbox } from './outbox.svelte';
  import { study } from './study.svelte';
  import { update } from './update.svelte';

  type Screen = 'read' | 'cards' | 'words' | 'grammar' | 'memory' | 'settings';
  let screen = $state<Screen>('read');
  let topic = $state('');

  const due = $derived(study.progress?.stats.due ?? 0);
  const tabs = $derived<[Screen, string, IconName][]>([
    ['cards', 'Cards', 'cards'],
    ['words', 'Words', 'list'],
    ['grammar', 'Grammar', 'grammar'],
    ['memory', 'Memory', 'memory'],
  ]);

  study.load();
  update.lookQuietly();

  // Reviews fall due while the app is open.
  $effect(() => {
    const timer = setInterval(study.refresh, 60_000);
    return () => clearInterval(timer);
  });

  // Feedback written without internet goes when there is some: now, when it returns, when a phone shows the app again, and every hour.
  $effect(() => {
    outbox.sendQuietly();
    const timer = setInterval(outbox.sendQuietly, 3_600_000);
    return () => clearInterval(timer);
  });

  function openTopic(id: string) {
    topic = id;
    screen = 'grammar';
  }
</script>

<svelte:window ononline={outbox.sendQuietly} />
<svelte:document onvisibilitychange={() => { if (!document.hidden) outbox.sendQuietly(); }} />

<header>
  <h1 class="hidden">Sirag Bible</h1>
  {#if study.progress && study.content}<PlacePicker away={screen !== 'read'} chosen={() => (screen = 'read')} />{/if}
  {#if study.content}
    <button class="icon settings" aria-label="Settings" title="Settings" aria-current={screen === 'settings' ? 'page' : undefined} onclick={() => { screen = screen === 'settings' ? 'read' : 'settings'; scrollTo(0, 0); }}><Icon name="settings" size={22} /></button>
  {/if}
  {#if study.content && screen === 'read'}<NewWordsSwitch />{/if}
  <nav aria-label="Screens">
    {#each tabs as [id, label, icon] (id)}
      <button aria-current={screen === id ? 'page' : undefined} onclick={() => (screen = screen === id ? 'read' : id)}>
        <Icon name={icon} size={19} /><span>{label}</span>{#if id === 'cards' && due}<span class="due">{due}</span>{/if}
      </button>
    {/each}
  </nav>
</header>

<main>
  <NewVersion />
  {#if study.error}
    <p class="error" role="alert">{study.error}</p>
  {/if}
  {#if study.content && study.progress && study.chapter}
    {#if screen === 'read'}
      <Read {openTopic} />
    {:else if screen === 'cards'}
      <Cards />
    {:else if screen === 'words'}
      <Words />
    {:else if screen === 'memory'}
      <Memory />
    {:else if screen === 'settings'}
      <Settings />
    {:else}
      <Grammar {topic} />
    {/if}
    <About />
  {:else if !study.error}
    <p class="muted">Loading the Bible…</p>
  {/if}
</main>

<style>
  header {
    position: sticky;
    top: 0;
    z-index: 2;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem 1.5rem;
    padding: 0.6rem 1.5rem;
    border-bottom: 1px solid var(--line);
    background: var(--surface);
  }
  .hidden { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .settings { margin-inline-start: auto; border-color: transparent; background: none; color: var(--muted); }
  .settings[aria-current] { background: var(--accent-soft); color: var(--accent); }
  nav { display: flex; flex-wrap: wrap; gap: 0.25rem; }
  nav button { display: inline-flex; align-items: center; gap: 0.45rem; padding-inline: 0.8rem; border-color: transparent; background: none; color: var(--muted); }
  nav button[aria-current] { background: var(--accent-soft); color: var(--accent); font-weight: 600; }
  .due { min-width: 1.4rem; padding: 0 0.4rem; border-radius: 1rem; background: var(--gold); color: #2b1f00; font-size: 0.8rem; font-weight: 600; text-align: center; }
  main { max-width: 78rem; margin: 0 auto; padding: 1.25rem 1.5rem 2rem; }
  .error { margin-bottom: 1rem; padding: 0.75rem 1rem; border-radius: 10px; background: var(--warn-bg); }
  @media (max-width: 44rem) {
    /* The right side is kept for the settings. */
    .settings { position: absolute; right: 0.5rem; top: calc(0.4rem + env(safe-area-inset-top)); }
    header { justify-content: center; gap: 0 0.25rem; padding: calc(0.4rem + env(safe-area-inset-top)) 3.25rem 0.4rem 0.5rem; }
    main { padding: 1rem 1rem calc(var(--tabs) + 1.5rem); }
    nav {
      position: fixed;
      inset: auto 0 0;
      z-index: 3;
      display: grid;
      grid-template-columns: repeat(4, 1fr);
      gap: 0;
      height: var(--tabs);
      padding: 0.25rem 0.25rem var(--bottom);
      border-top: 1px solid var(--line);
      background: var(--surface);
    }
    nav button { position: relative; flex-direction: column; justify-content: center; gap: 0.1rem; padding: 0; font-size: 0.74rem; }
    nav button[aria-current] { background: none; }
    nav button :global(svg) { width: 1.5rem; height: 1.5rem; }
    .due { position: absolute; top: 0; left: calc(50% + 0.3rem); font-size: 0.7rem; }
  }
</style>
