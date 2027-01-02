<script lang="ts">
  import Setting from './Setting.svelte';
  import { isLast, type Meaning } from './view.svelte';

  /** What the meanings of words are in. One of them always stays on. */
  let { on, toggle }: { on: Partial<Record<Meaning, boolean>>; toggle: (id: Meaning) => void } = $props();

  const choices: [Meaning, string, string][] = [
    ['interlinear', 'Interlinear', 'Arabic for that exact word. Greek has none yet, so it shows the Van Dyck'],
    ['arabic', 'Van Dyck', 'The words of the Arabic Bible'],
    ['english', 'English', 'A short meaning'],
  ];
</script>

<div>
  {#each choices as [id, label, about] (id)}
    <Setting {label} {about} on={!!on[id]} locked={isLast(on, id)} toggle={() => toggle(id)} />
  {/each}
</div>
