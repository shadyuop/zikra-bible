/**
 * Finds when each word is said in a recording of a whole verse, by comparing it with separate
 * recordings of the same words (dynamic time warping over MFCCs). All sound is mono at RATE.
 */
export const RATE = 16_000;

const FRAME = 400;
const HOP = 320;
const FFT = 512;
const MELS = 26;
const COEFFICIENTS = 12;
/** A frame this much quieter than the loud parts counts as silence. */
const SILENCE_DB = 32;
/** In seconds. */
const PAUSE = 0.12;
/** In frames. */
const NEAR = 5;

const window = Float32Array.from({ length: FRAME }, (_, i) => 0.54 - 0.46 * Math.cos((2 * Math.PI * i) / (FRAME - 1)));
const mel = (hz: number) => 2595 * Math.log10(1 + hz / 700);
const filters = Array.from({ length: MELS }, (_, m) => {
  const [low, high] = [mel(80), mel(7600)];
  const edge = (i: number) => low + ((high - low) * i) / (MELS + 1);
  const [from, middle, to] = [edge(m), edge(m + 1), edge(m + 2)];
  return Float32Array.from({ length: FFT / 2 }, (_, bin) => {
    const at = mel((bin * RATE) / FFT);
    return Math.max(0, Math.min((at - from) / (middle - from), (to - at) / (to - middle)));
  });
});

/** In place, for a length that is a power of two. */
function fourier(re: Float32Array, im: Float32Array) {
  const n = re.length;
  for (let i = 1, j = 0; i < n; i++) {
    let bit = n >> 1;
    for (; j & bit; bit >>= 1) j ^= bit;
    j ^= bit;
    if (i < j) [re[i], re[j]] = [re[j]!, re[i]!];
  }
  for (let size = 2; size <= n; size *= 2) {
    for (let k = 0; k < size / 2; k++) {
      const [c, s] = [Math.cos((2 * Math.PI * k) / size), -Math.sin((2 * Math.PI * k) / size)];
      for (let a = k; a < n; a += size) {
        const b = a + size / 2;
        const [x, y] = [re[b]! * c - im[b]! * s, re[b]! * s + im[b]! * c];
        re[b] = re[a]! - x;
        im[b] = im[a]! - y;
        re[a]! += x;
        im[a]! += y;
      }
    }
  }
}

interface Frame {
  /** In seconds from the start of the sound. */
  at: number;
  shape: Float32Array;
}

/** The frames that aren't silent. */
export function voiced(sound: Float32Array): Frame[] {
  const count = Math.max(0, Math.floor((sound.length - FRAME) / HOP) + 1);
  const loudness = Float32Array.from({ length: count }, (_, f) => {
    let sum = 1e-9;
    for (let i = f * HOP; i < f * HOP + FRAME; i++) sum += sound[i]! ** 2;
    return 10 * Math.log10(sum);
  });
  const loud = [...loudness].sort((a, b) => a - b)[Math.floor(count * 0.95)] ?? 0;
  const frames: Frame[] = [];
  for (let f = 0; f < count; f++) {
    if (loudness[f]! < loud - SILENCE_DB) continue;
    const [re, im] = [new Float32Array(FFT), new Float32Array(FFT)];
    for (let i = 0; i < FRAME; i++) {
      const at = f * HOP + i;
      re[i] = (sound[at]! - 0.97 * (sound[at - 1] ?? 0)) * window[i]!;
    }
    fourier(re, im);
    const energies = filters.map((filter) => {
      let sum = 1e-9;
      for (let b = 0; b < FFT / 2; b++) if (filter[b]) sum += filter[b]! * (re[b]! ** 2 + im[b]! ** 2);
      return Math.log(sum);
    });
    const shape = Float32Array.from({ length: COEFFICIENTS }, (_, c) =>
      energies.reduce((sum, e, m) => sum + e * Math.cos((Math.PI * (c + 1) * (m + 0.5)) / MELS), 0));
    frames.push({ at: (f * HOP) / RATE, shape });
  }
  return frames;
}

/** Removes what is constant in a voice or recording, so that two voices can be compared. */
function normalise(frames: Frame[]) {
  for (let c = 0; c < COEFFICIENTS; c++) {
    const mean = frames.reduce((sum, f) => sum + f.shape[c]!, 0) / frames.length;
    const spread = Math.sqrt(frames.reduce((sum, f) => sum + (f.shape[c]! - mean) ** 2, 0) / frames.length) || 1;
    for (const f of frames) f.shape[c] = (f.shape[c]! - mean) / spread;
  }
}

/** When each word starts, in seconds. A word without its own recording gets Infinity. */
export function align(reading: Float32Array, words: (Float32Array | null)[]): number[] {
  const said = voiced(reading);
  const firsts: number[] = [];
  const model: Frame[] = [];
  for (const word of words) {
    firsts.push(word ? model.length : Infinity);
    if (word) model.push(...voiced(word));
  }
  const [rows, columns] = [said.length, model.length];
  if (!rows || !columns) return words.map(() => Infinity);
  normalise(said);
  normalise(model);

  // cost[r, c]: the best match of the reading up to r with the words up to c.
  let above = new Float32Array(columns).fill(Infinity);
  const steps = new Uint8Array(rows * columns); // 0: both move on, 1: only the reading, 2: only the words
  for (let r = 0; r < rows; r++) {
    const row = new Float32Array(columns);
    const a = said[r]!.shape;
    for (let c = 0; c < columns; c++) {
      const b = model[c]!.shape;
      let distance = 0;
      for (let i = 0; i < COEFFICIENTS; i++) distance += (a[i]! - b[i]!) ** 2;
      distance = Math.sqrt(distance);
      const both = r && c ? above[c - 1]! + distance : r || c ? Infinity : distance;
      const reading = r ? above[c]! + distance * 1.1 : Infinity;
      const word = c ? row[c - 1]! + distance * 1.1 : Infinity;
      const best = Math.min(both, reading, word);
      row[c] = best;
      steps[r * columns + c] = best === both ? 0 : best === reading ? 1 : 2;
    }
    above = row;
  }
  /** A word can't start just before a pause: then it starts after it. */
  const afterPause = (r: number) => {
    for (let next = r + 1; next <= r + NEAR && next < rows; next++) {
      if (said[next]!.at - said[next - 1]!.at > PAUSE) return next;
    }
    return r;
  };
  const reached = new Float32Array(columns);
  for (let r = rows - 1, c = columns - 1; r >= 0 && c >= 0; ) {
    reached[c] = said[afterPause(r)]!.at;
    const step = steps[r * columns + c];
    if (step !== 2) r--;
    if (step !== 1) c--;
  }
  return firsts.map((first) => reached[first] ?? Infinity);
}
