<script lang="ts">
  import { topics as all } from './grammar';
  import { study, testaments } from './study.svelte';
  import type { Testament } from './api';

  let { topic }: { topic: string } = $props();

  /** Greek topics have ids that start with "g-". */
  const testamentOf = (id: string): Testament => (id.startsWith('g-') ? 'new' : 'old');
  let testament = $derived(topic ? testamentOf(topic) : study.testament);
  const topics = $derived(all.filter((t) => testamentOf(t.id) === testament));

  function scrollTo(id: string) {
    document.getElementById(`topic-${id}`)?.scrollIntoView();
  }
  $effect(() => scrollTo(topic));
</script>

<div class="row which" role="group" aria-label="Language">
  {#each ['old', 'new'] as const as t (t)}
    <button aria-pressed={testament === t} onclick={() => (testament = t)}>{t === 'old' ? 'Hebrew' : 'Greek'} <small>{testaments[t]}</small></button>
  {/each}
</div>
<div class="layout">
  <nav aria-label="Grammar topics">
    {#each topics as t (t.id)}<button class="link" onclick={() => scrollTo(t.id)}>{t.title}</button>{/each}
  </nav>
  <div class="stack">
    {#each topics as t (t.id)}
      <section class="panel stack" id="topic-{t.id}">
        <h2>{t.title}</h2>
        {#each t.body as paragraph}<p>{paragraph}</p>{/each}
        <div class="examples">
          {#each t.examples as e}
            <span lang={/[\u0590-\u05ff]/.test(e.hebrew) ? 'he' : /[\u0370-\u03ff]/.test(e.hebrew) ? 'grc' : undefined} class="big">{e.hebrew}</span>
            <span lang="ar" class="big">{e.arabic ?? ''}</span>
            <span>{e.meaning}</span>
          {/each}
        </div>
      </section>
    {/each}
  </div>
</div>

<style>
  .which { margin-bottom: 1rem; }
  small { opacity: 0.75; }
  .layout { display: grid; grid-template-columns: 15rem minmax(0, 1fr); gap: 2rem; align-items: start; }
  nav { position: sticky; top: 5rem; display: grid; gap: 0.6rem; }
  nav button { text-align: start; text-decoration: none; }
  nav button:hover { text-decoration: underline; }
  section { scroll-margin-top: 5rem; }
  section p { max-width: 42rem; }
  .examples { display: grid; grid-template-columns: auto auto 1fr; gap: 0.4rem 1.5rem; align-items: baseline; }
  .big { font-size: 1.35rem; text-align: start; }
  @media (max-width: 48rem) { .layout { grid-template-columns: minmax(0, 1fr); gap: 1rem; } nav { position: static; } }
  @media (max-width: 44rem) {
    nav { display: flex; gap: 0.5rem; margin: 0 -1rem; padding: 0 1rem 0.25rem; overflow-x: auto; scrollbar-width: none; }
    nav button { flex: none; min-height: 2.6rem; padding: 0 0.9rem; border: 1px solid var(--line); border-radius: 1.3rem; background: var(--surface); }
    .examples { grid-template-columns: auto 1fr; gap: 0 1rem; }
    .examples > :nth-child(3n) { grid-column: 1 / -1; margin-bottom: 0.7rem; padding-bottom: 0.7rem; border-bottom: 1px solid var(--line); }
  }
</style>
