/** How far the reader has scrolled through the story: 1.5 is halfway through its second part. Each part begins as its words arrive. */
export function storyTime(sections: HTMLElement[]): number {
  const view = window.innerHeight, top = window.scrollY, last = sections.at(-1)!;
  const starts = sections.map((s, i) => (i === 0 ? 0 : s.offsetTop - view * 0.55));
  starts.push(last.offsetTop + last.offsetHeight - view);
  for (let i = 0; i < sections.length; i++) {
    if (top < starts[i + 1]!) return i + clamp((top - starts[i]!) / (starts[i + 1]! - starts[i]!));
  }
  return sections.length;
}

export const clamp = (x: number, low = 0, high = 1) => Math.min(Math.max(x, low), high);
export const mix = (a: number, b: number, x: number) => a + (b - a) * x;
export const ease = (x: number) => { const c = clamp(x); return c * c * (3 - 2 * c); };
/** 0 before `from`, 1 after `to`, smooth between them. */
export const between = (time: number, from: number, to: number) => ease((time - from) / (to - from));

/** The value at a time, from a list of [time, value] in order. */
export function track(time: number, keys: [time: number, value: number][]): number {
  for (let i = 1; i < keys.length; i++) {
    const [from, a] = keys[i - 1]!, [to, b] = keys[i]!;
    if (time < to) return mix(a, b, between(time, from, to));
  }
  return keys.at(-1)![1];
}

/** The same, but at an even speed between the moments. */
export function along(time: number, keys: [time: number, value: number][]): number {
  if (time <= keys[0]![0]) return keys[0]![1];
  for (let i = 1; i < keys.length; i++) {
    const [from, a] = keys[i - 1]!, [to, b] = keys[i]!;
    if (time < to) return mix(a, b, (time - from) / (to - from));
  }
  return keys.at(-1)![1];
}
