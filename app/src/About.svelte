<script lang="ts">
  import Feedback from './Feedback.svelte';
  import { spoken, update } from './update.svelte';

  let writing = $state(false);
</script>

<footer>
  <p><strong>Sirag Bible {spoken(__APP_VERSION__)}</strong></p>
  <p>Sirag, <span lang="ar">سِراج</span>, is Arabic for lamp: “Your word is a lamp to my feet, and a light for my path.” Psalm 119:105</p>
  <p>Created by Shady Sa3id Samuel</p>
  <p lang="ar"><bdi>إعداد شادي سعيد رياض صموئيل</bdi></p>
  <div class="row">
    <button onclick={() => (writing = true)}>Send feedback</button>
    <button disabled={update.busy} onclick={update.look}>Check for updates</button>
    <span role="status">{#if !update.version}{update.notice}{/if}</span>
  </div>
  <details>
    <summary>Sources and credits</summary>
    <ul>
      <li>Hebrew and Greek texts, word data and dictionaries: STEPBible.org, CC BY 4.0.</li>
      <li>Greek readings: Theodosis Karvounakis, produced by Matthias Müller, public domain (archive.org). Verse times: Global Bible Tools.</li>
      <li>Van Dyck Arabic linked to the Hebrew and Greek: STEPBible.org and Arabic Bible Outreach Ministry, CC BY-SA 4.0. Rearranged here by Hebrew and Greek word.</li>
      <li>الترجمة العربية المشتركة, Good News Arabic 2025: © 2026 Bible Society in Lebanon, from eBible.org, CC BY-NC-ND 4.0. Unchanged, and not to be sold; only its verse numbers follow the other translations here.</li>
      <li>كتاب الحياة مجانى, Biblica® Open New Arabic Version: © 1988, 1997, 2012 Biblica, Inc.®, from eBible.org, CC BY-SA 4.0. Unchanged. Free from www.biblica.com and open.bible.</li>
      <li>English: World English Bible, Berean Standard Bible and King James Version, public domain; from eBible.org.</li>
      <li>Literal Standard Version: © 2020 Covenant Press, from eBible.org, CC BY-SA 4.0. Without its marks between lines of poetry.</li>
      <li>Free Bible Version: © 2018 Dr. Jonathan Gallagher, from eBible.org, CC BY-SA 4.0. Without its notes and headings.</li>
      <li>Coptic: the Bohairic New Testament from eBible.org, public domain, checked against Horner’s edition, which fills the verses it lacks.</li>
      <li>Verse readings: Hebrew reading by Rabbi Dan Be'eri (CC BY-SA 3.0), compiled at archive.org; chapter files and verse timings from Global Bible Tools. Cut into verses by Hinneh. Where a verse has no reading, the app puts the word recordings together. The word marked while a person reads is found by comparing the two voices, so it can be slightly off.</li>
      <li>Word recordings: Hinneh — L.J. (Love Jesus), https://hinneh.us/, CC BY 4.0. This is a computer voice, and Hinneh is still checking it.</li>
      <li>Pictures: Hinneh, CC0 1.0. They were made with AI, show one interpretation, and are still being checked by Hinneh.</li>
      <li>Each picture and recording is downloaded from hinneh.us the first time you open its chapter, then kept on this computer.</li>
      <li>Fonts: Ezra SIL for Hebrew, SIL International; Noto Sans Coptic, the Noto Project. Both under the SIL Open Font License.</li>
      <li>When words come back in Cards: FSRS, by Open Spaced Repetition.</li>
      <li>Arabic under each Hebrew word, related Arabic words and grammar pages: drafted by Claude. No specialist has checked them.</li>
    </ul>
  </details>
</footer>

{#if writing}<Feedback close={() => (writing = false)} />{/if}

<style>
  footer { display: grid; gap: 0.6rem; margin-top: 2rem; padding-top: 1rem; border-top: 1px solid var(--line); font-size: 0.9rem; color: var(--muted); }
  p { direction: ltr; margin: 0; text-align: left; }
  summary { cursor: pointer; }
  ul { padding-inline-start: 1.2rem; }
</style>
