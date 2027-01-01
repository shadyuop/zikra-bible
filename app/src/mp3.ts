/** Finds a part of a long MP3 file, so that one verse can be heard without downloading or decoding its whole chapter.
    The files must have one bitrate throughout, as the Greek readings do. */

const KBPS = {
  1: [0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320],
  2: [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160],
};
const RATES = [44_100, 48_000, 32_000];
/** A frame can use bytes of the frames before it, so a few more are decoded and then dropped. */
const BEFORE = 10;

/** One layer III frame at a position: its length in bytes and in seconds. */
function frame(bytes: Uint8Array, at: number): { length: number; seconds: number } | undefined {
  if (bytes[at] !== 0xff || (bytes[at + 1]! & 0xe0) !== 0xe0) return undefined;
  const version = (bytes[at + 1]! >> 3) & 3; // 3: MPEG 1, 2: MPEG 2, 0: MPEG 2.5
  const layer = (bytes[at + 1]! >> 1) & 3;
  const kbps = KBPS[version === 3 ? 1 : 2][bytes[at + 2]! >> 4];
  const base = RATES[(bytes[at + 2]! >> 2) & 3];
  if (version === 1 || layer !== 1 || !kbps || !base) return undefined;
  const rate = version === 3 ? base : version === 2 ? base / 2 : base / 4;
  const perFrame = version === 3 ? 1152 : 576;
  const padding = (bytes[at + 2]! >> 1) & 1;
  return { length: Math.floor((perFrame / 8) * ((kbps * 1000) / rate)) + padding, seconds: perFrame / rate };
}

/** The first place from `at` where two frames follow each other. One alone can be sound that looks like a frame. */
function firstFrame(bytes: Uint8Array, at: number) {
  for (; at < bytes.length; at++) {
    const f = frame(bytes, at);
    if (f && frame(bytes, at + f.length)) return { at, ...f };
  }
  throw new Error('This recording couldn’t be read.');
}

/** What the start of a file says about the rest. */
export interface Layout {
  /** Where the sound starts. */
  sound: number;
  bytesPerSecond: number;
  /** How long a frame lasts. */
  seconds: number;
}

/** How much of a file `layout` needs. A cover picture of up to 80 kB comes first. */
export const START = 100_000;

export function layout(start: ArrayBuffer): Layout {
  const bytes = new Uint8Array(start);
  const tagged = bytes[0] === 0x49 && bytes[1] === 0x44 && bytes[2] === 0x33;
  const first = firstFrame(bytes, tagged ? 10 + ((bytes[6]! << 21) | (bytes[7]! << 14) | (bytes[8]! << 7) | bytes[9]!) : 0);
  // The first frame can hold facts about the file instead of sound.
  const info = /Xing|Info/.test(String.fromCharCode(...bytes.subarray(first.at + 4, first.at + 44)));
  const kbps = KBPS[((bytes[first.at + 1]! >> 3) & 3) === 3 ? 1 : 2][bytes[first.at + 2]! >> 4]!;
  return { sound: first.at + (info ? first.length : 0), bytesPerSecond: kbps * 125, seconds: first.seconds };
}

/** The bytes to ask for to hear `start` to `end`. */
export function range({ sound, bytesPerSecond, seconds }: Layout, start: number, end: number): [number, number] {
  const at = (time: number) => sound + Math.floor(Math.max(0, time) * bytesPerSecond);
  return [at(start - (BEFORE + 1) * seconds), at(end + 0.1 + 2 * seconds)];
}

/** Sound that can be decoded, from bytes that began at `from` in the file, and how many seconds into it `start` is. */
export function trim(data: ArrayBuffer, from: number, { sound, bytesPerSecond, seconds }: Layout, start: number) {
  const { at } = firstFrame(new Uint8Array(data), 0);
  const before = Math.round((from + at - sound) / (bytesPerSecond * seconds));
  return { data: data.slice(at), skip: Math.max(0, start - before * seconds) };
}
