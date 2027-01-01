import { MediaQuery } from 'svelte/reactivity';

/** Whether the screen is as narrow as a phone. The styles use the same width. */
export const phone = new MediaQuery('max-width: 44rem');
