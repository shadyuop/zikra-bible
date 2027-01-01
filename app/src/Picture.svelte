<script lang="ts">
  import { mediaUrl, type Picture } from './api';

  let { picture, size }: { picture: Picture | null; size: number } = $props();
  let missing = $state<string>();
</script>

<!-- Offline, a picture that was never downloaded leaves its space empty. -->
{#if picture && missing !== picture.file}
  <img src={mediaUrl(picture.file)} alt={picture.alt} width={size} height={size} onerror={() => (missing = picture.file)} />
{:else}
  <span style:width="{size}px" style:height="{size}px"></span>
{/if}

<style>
  img, span { display: block; }
</style>
