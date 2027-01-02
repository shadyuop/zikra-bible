<script lang="ts">
  import MeaningList from './MeaningList.svelte';
  import Setting from './Setting.svelte';
  import VersionList from './VersionList.svelte';
  import { reading, speeds } from './player.svelte';
  import { isLast, meanings, onPicture, toggle, toggleMeaning, toggleOnPicture, toggleTranslation, toggleUnderWords, translations, underWords, view } from './view.svelte';

  // Every choice about how the app looks and sounds. The quick buttons beside a verse change the same ones.
</script>

<h2>Settings</h2>
<div class="groups">
  <div class="stack">
    <section class="panel">
      <h3>Reading</h3>
      <Setting icon="cards" label="New words" about="Learn a verse’s new words before you read it" on={view.newWords} toggle={() => toggle('newWords')} />
      <Setting icon="picture" label="Pictures" about="A picture under each word" on={view.pictures} toggle={() => toggle('pictures')} />
      <Setting icon="colours" label="Colours" about="Verbs, nouns and other kinds of word" on={view.colours} toggle={() => toggle('colours')} />
      <Setting icon="grammar" label="Cases" about="Colours Greek words by their job in the sentence instead" on={view.cases} toggle={() => toggle('cases')} />
      <Setting icon="languages" label="Meaning" about="What each word means, under it" on={view.arabic} toggle={() => toggle('arabic')} />
      <Setting icon="letters" label="Pronounce" about="Each word in Latin letters" on={view.sounds} toggle={() => toggle('sounds')} />
      <Setting icon="columns" label="Side by side" about="The translation beside the verse, not under it" on={view.split} toggle={() => toggle('split')} />
    </section>
    <section class="panel">
      <h3>Listening</h3>
      <Setting icon="sound" label="Sound" about="Hear each word you choose in a verse" on={view.hear} toggle={() => toggle('hear')} />
      <div class="speed">
        <p>Reading speed</p>
        <div class="speeds" role="group" aria-label="Reading speed">
          {#each speeds as [speed, label] (speed)}
            <button aria-pressed={reading.speed === speed} onclick={() => reading.setSpeed(speed)}>{label} <small>{speed}×</small></button>
          {/each}
        </div>
      </div>
    </section>
    <section class="panel">
      <h3>Meaning under the words</h3>
      <p class="muted small">In a verse, when Meaning is on.</p>
      <MeaningList on={underWords()} toggle={toggleUnderWords} />
    </section>
    <section class="panel">
      <h3>Cards and word lists</h3>
      <p class="muted small">What each word means, in one or more of these.</p>
      <MeaningList on={meanings} toggle={toggleMeaning} />
    </section>
  </div>
  <section class="panel list">
    <div>
      <h3>On the picture</h3>
      <p class="muted small">Written over the verse’s picture. Turn them all off to see only the picture.</p>
    </div>
    <VersionList on={onPicture} toggle={toggleOnPicture} first={{ id: 'original', name: 'Hebrew or Greek', about: 'The original' }} />
  </section>
  <section class="panel list">
    <div>
      <h3>Translations</h3>
      <p class="muted small">Shown with each verse.</p>
    </div>
    <VersionList on={translations} toggle={toggleTranslation} locked={(id) => isLast(translations, id)} />
  </section>
</div>

<style>
  h2 { margin-bottom: 1rem; font-size: 1.35rem; }
  h3 { font-size: 1.1rem; }
  .groups { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(20rem, 100%), 1fr)); gap: 1.25rem; align-items: start; }
  .list { display: grid; gap: 0.9rem; }
  .speed { display: grid; gap: 0.5rem; padding-top: 0.7rem; }
  .speeds { display: grid; grid-template-columns: repeat(3, 1fr); gap: 0.35rem; }
  .speeds button { padding-inline: 0.25rem; white-space: nowrap; }
</style>
