import type { Attachment } from 'svelte/attachments';

/** Far enough, and clearly sideways, to be meant. In pixels. */
const FAR = 55;
/** The phone's own back gesture starts this close to an edge. */
const EDGE = 24;
/** In milliseconds. */
const QUICK = 700;

/** Calls `swiped` when one finger moves quickly to the left or right over the element. */
export const swipe = (swiped: (to: 'left' | 'right') => void): Attachment<HTMLElement> => (element) => {
  let from: { x: number; y: number; at: number } | undefined;
  const start = (event: TouchEvent) => {
    const { clientX: x, clientY: y } = event.touches[0]!;
    // These use sideways movement themselves.
    const taken = (event.target as HTMLElement).closest('input, textarea, select, dialog');
    from = event.touches.length > 1 || taken || x < EDGE || x > innerWidth - EDGE ? undefined : { x, y, at: event.timeStamp };
  };
  const end = (event: TouchEvent) => {
    if (!from) return;
    const { clientX, clientY } = event.changedTouches[0]!;
    const [across, down, took] = [clientX - from.x, clientY - from.y, event.timeStamp - from.at];
    from = undefined;
    if (took < QUICK && Math.abs(across) > FAR && Math.abs(across) > 2 * Math.abs(down)) swiped(across > 0 ? 'right' : 'left');
  };
  const cancel = () => (from = undefined);
  element.addEventListener('touchstart', start, { passive: true });
  element.addEventListener('touchend', end);
  element.addEventListener('touchcancel', cancel);
  return () => {
    element.removeEventListener('touchstart', start);
    element.removeEventListener('touchend', end);
    element.removeEventListener('touchcancel', cancel);
  };
};
