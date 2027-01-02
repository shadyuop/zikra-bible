import type { Attachment } from 'svelte/attachments';

/** As long as phones take to tell a press from a tap. In milliseconds. */
const LONG = 450;
/** A finger is never quite still. In pixels. */
const STILL = 10;

/** Calls `held` when the element is pressed for long, or clicked with the right button. The press is then not a click too. */
export const hold = (held: () => void): Attachment<HTMLElement> => (element) => {
  let timer: ReturnType<typeof setTimeout> | undefined;
  let from = { x: 0, y: 0 };
  let done = false;

  // What opened can lie under the finger when it is lifted, so the click is stopped wherever it lands.
  const swallow = (event: Event) => {
    event.preventDefault();
    event.stopPropagation();
  };
  const fire = () => {
    done = true;
    addEventListener('click', swallow, true);
    held();
  };
  const down = (event: PointerEvent) => {
    done = false;
    if (event.button !== 0 || !event.isPrimary) return;
    from = { x: event.clientX, y: event.clientY };
    timer = setTimeout(fire, LONG);
  };
  const move = (event: PointerEvent) => {
    if (Math.hypot(event.clientX - from.x, event.clientY - from.y) > STILL) clearTimeout(timer);
  };
  const up = () => {
    clearTimeout(timer);
    if (done) setTimeout(() => removeEventListener('click', swallow, true), 50);
  };
  const menu = (event: Event) => {
    event.preventDefault(); // Android also asks for its own menu after a long press.
    clearTimeout(timer);
    if (!done) held();
    done = true;
  };
  element.addEventListener('pointerdown', down);
  element.addEventListener('pointermove', move);
  element.addEventListener('contextmenu', menu);
  addEventListener('pointerup', up);
  addEventListener('pointercancel', up);
  return () => {
    clearTimeout(timer);
    removeEventListener('click', swallow, true);
    element.removeEventListener('pointerdown', down);
    element.removeEventListener('pointermove', move);
    element.removeEventListener('contextmenu', menu);
    removeEventListener('pointerup', up);
    removeEventListener('pointercancel', up);
  };
};
