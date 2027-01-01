<script lang="ts">
  import CardStack from './CardStack.svelte';
  import { call, type Lemma } from './api';
  import { scopeName, setsOf, type CardSet, type Scope } from './sets';
  import { study } from './study.svelte';

  /** Many books have hundreds of sets, and the first ones matter most. */
  const PAGE = 12;

  let scope = $state<Scope>('chapter');
  let shown = $state(PAGE);
  let stack = $state.raw<{ title: string; words: Lemma[]; look?: boolean }>();
  /** A set with nothing to answer now. */
  let resting = $state.raw<CardSet>();

  const sets = $derived(setsOf(scope));
  const due = $derived(study.progress!.stats.due);
  const next = $derived(study.progress!.stats.next_due_at);
  const scopes: Scope[] = ['chapter', 'book', 'testament'];

  const dueWords = async () => (await call('due', {})).map((d) => d.lemma);

  const review = () => study.run(async () => void (stack = { title: 'Review', words: await dueWords() }));

  const open = (set: CardSet) =>
    study.run(async () => {
      const waiting = new Set((await dueWords()).map((l) => l.id));
      const words = set.words.filter((l) => study.status(l.id) === 'new' || waiting.has(l.id));
      resting = words.length ? undefined : set;
      if (words.length) stack = { title: `${scopeName(scope)}, ${set.name.toLowerCase()}`, words };
    });

  function when(seconds: number): string {
    return new Date(seconds * 1000).toLocaleString([], { weekday: 'long', day: 'numeric', month: 'long', hour: 'numeric', minute: '2-digit' });
  }
</script>

{#if stack}
  <CardStack {...stack} close={() => { stack = undefined; study.refresh(); }} />
{:else}
  <div class="stack">
    <section class="panel today">
      <div>
        <h2>{due ? `${due} ${due === 1 ? 'word' : 'words'} to review` : 'Nothing to review right now'}</h2>
        <p class="muted">
          {#if due}Each word comes back just before you would forget it.
          {:else if next}Your next word is due {when(next)}.
          {:else}Start a set below, and its words will come back here.{/if}
        </p>
      </div>
      {#if due}<button class="primary" onclick={review}>Review now</button>{/if}
    </section>

    <h2>New words in sets</h2>
    <div class="row scopes" role="group" aria-label="Words from">
      {#each scopes as s (s)}
        <button aria-pressed={scope === s} onclick={() => { scope = s; shown = PAGE; resting = undefined; }}>{scopeName(s)}</button>
      {/each}
    </div>
    <p class="muted small">The most common words come first, so each set helps you read as much as possible.</p>
    <ul>
      {#each sets.slice(0, shown) as set (set.name)}
        <li class="panel">
          <div class="head">
            <h3>{set.name}</h3>
            <button class={{ primary: set.count.new > 0 }} onclick={() => open(set)}>{set.count.new === set.words.length ? 'Start' : 'Continue'}</button>
          </div>
          <div class="bar" aria-hidden="true">
            <span class="known" style:width="{(100 * set.count.known) / set.words.length}%"></span>
            <span class="learning" style:width="{(100 * set.count.learning) / set.words.length}%"></span>
          </div>
          <p class="muted small">{set.count.new} new · {set.count.learning} learning · {set.count.known} known</p>
          {#if resting?.name === set.name}
            <p class="small" role="status">
              You have answered all of these, and waiting a little helps you remember them.
              <button class="link small" onclick={() => (stack = { title: set.name, words: set.words, look: true })}>Look through them anyway</button>
            </p>
          {/if}
        </li>
      {/each}
    </ul>
    {#if sets.length > shown}
      <div><button onclick={() => (shown += PAGE)}>Show more sets</button></div>
    {/if}
  </div>
{/if}

<style>
  .today { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.8rem; }
  ul { display: grid; grid-template-columns: repeat(auto-fill, minmax(17rem, 1fr)); gap: 0.8rem; margin: 0; padding: 0; list-style: none; }
  li { display: grid; gap: 0.6rem; align-content: start; padding: 1rem; }
  .head { display: flex; align-items: center; justify-content: space-between; }
  .bar { display: flex; overflow: hidden; height: 0.5rem; border-radius: 1rem; background: var(--line); }
  .known { background: var(--accent); }
  .learning { background: var(--gold); }
</style>
