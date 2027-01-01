/** Cuts a part out of an MP3 file without decoding the rest: a whole chapter would need hundreds of megabytes. */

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

/** The bytes that hold `start` to `end`, and how many seconds into them `start` is. */
export function cut(data: ArrayBuffer, start: number, end: number): { data: ArrayBuffer; skip: number } {
  const bytes = new Uint8Array(data);
  let at = 0;
  if (bytes[0] === 0x49 && bytes[1] === 0x44 && bytes[2] === 0x33) {
    at = 10 + ((bytes[6]! << 21) | (bytes[7]! << 14) | (bytes[8]! << 7) | bytes[9]!);
  }
  const frames: number[] = [];
  let seconds = 0;
  let first = true;
  while (at < bytes.length) {
    const f = frame(bytes, at);
    if (!f) {
      at++;
      continue;
    }
    // The first frame can hold facts about the file instead of sound.
    const info = first && /Xing|Info/.test(String.fromCharCode(...bytes.subarray(at + 4, at + 44)));
    first = false;
    if (!info) {
      seconds = f.seconds;
      frames.push(at);
      if (frames.length * seconds > end + 0.1) {
        at += f.length;
        break;
      }
    }
    at += f.length;
  }
  const from = Math.max(0, Math.floor(start / (seconds || 1)) - BEFORE);
  return { data: data.slice(frames[from] ?? 0, at), skip: start - from * seconds };
}
