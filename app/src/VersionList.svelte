<script lang="ts" generics="Id extends string">
  import { languages, type Translation } from './view.svelte';

  /** The translations by language, each to switch on or off. `first` comes before them. */
  let { on, toggle, locked = () => false, first }: {
    on: Partial<Record<Translation | Id, boolean>>;
    toggle: (id: Translation | Id) => void;
    locked?: (id: Translation | Id) => boolean;
    first?: { id: Id; name: string; about: string };
  } = $props();
</script>

{#snippet choice(id: Translation | Id, name: string, about: string, lang: string)}
  <label>
    <input type="checkbox" checked={on[id] ?? false} disabled={locked(id)} onchange={() => toggle(id)} />
    <span><strong {lang}>{name}</strong><small class="muted">{about}</small></span>
  </label>
{/snippet}

{#if first}<div>{@render choice(first.id, first.name, first.about, 'en')}</div>{/if}
{#each languages as { lang, name, english, versions } (lang)}
  <fieldset>
    <legend><span lang={lang === 'ar' ? 'ar' : 'en'}>{name}</span>{#if english}<small>{english}</small>{/if}</legend>
    {#each versions as [id, version, about] (id)}{@render choice(id, version, about, lang)}{/each}
  </fieldset>
{/each}

<style>
  label { display: flex; align-items: center; gap: 0.8rem; min-height: 2.9rem; cursor: pointer; }
  fieldset { min-width: 0; margin: 0; padding: 0; border: 0; }
  legend { display: inline-flex; align-items: center; gap: 0.5rem; margin-bottom: 0.2rem; padding: 0.15rem 0.8rem; border-radius: 1rem; background: var(--accent-soft); color: var(--accent); font-weight: 600; }
  label span { display: grid; line-height: 1.35; }
  input { width: 1.25rem; height: 1.25rem; accent-color: var(--accent); }
  strong { font-size: 1.1rem; direction: ltr; text-align: left; }
</style>
