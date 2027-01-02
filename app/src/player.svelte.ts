import { align, RATE } from './align';
import { layout, range, START, trim, type Layout } from './mp3';
import { mediaUrl, type Recording, type Verse, type Word } from './api';
import { study } from './study.svelte';

const MISSING = 'This recording isn’t on your computer yet. Connect to the internet and try again.';

/** A file, or only its bytes `from` to `to`. */
async function load(file: string, bytes?: [from: number, to: number]): Promise<ArrayBuffer> {
  const response = await fetch(mediaUrl(file) + (bytes ? `?bytes=${bytes.join('-')}` : '')).catch(() => undefined);
  if (!response?.ok) throw new Error(MISSING);
  return response.arrayBuffer();
}

/* ---------- One word ---------- */

let speakers: AudioContext | undefined;
let source: AudioBufferSourceNode | undefined;
let request = 0;

/** The recording playing now. Words share files, so it is compared as an object. */
let current = $state.raw<Recording | null>(null);

export const isPlaying = (recording: Recording | null) => recording !== null && recording === current;

function stopWord() {
  request++;
  source?.stop();
  source = undefined;
  current = null;
}

/** Plays a word, or stops it if it is the one playing. */
export async function toggle(recording: Recording) {
  if (isPlaying(recording)) stopWord();
  else await study.run(() => say(recording));
}

/** Plays a word from its start. */
export async function say(recording: Recording) {
  stopWord();
  reading.pause();
  const mine = request;
  current = recording;
  try {
    speakers ??= new AudioContext();
    await speakers.resume();
    const buffer = await speakers.decodeAudioData(await load(recording.file));
    if (mine !== request) return;
    const { start = 0, end } = recording;
    source = speakers.createBufferSource();
    source.buffer = buffer;
    source.connect(speakers.destination);
    const ended = new Promise((resolve) => source!.addEventListener('ended', resolve));
    source.start(0, start, end === undefined ? undefined : end - start);
    await ended;
  } finally {
    if (mine === request) current = null;
  }
}

/* ---------- The whole verse ---------- */

export const speeds: [number, string][] = [
  [0.65, 'Slow'],
  [0.85, 'Gentle'],
  [1, 'Normal'],
];

/** How a verse can be heard: read by a person, put together from its words, or not at all. */
export function howRead(verse: Verse): 'person' | 'words' | 'none' {
  if (verse.readings.length) return 'person';
  return verse.words.some((w) => w.audio) ? 'words' : 'none';
}

/** Sound at a chosen rate, mono. */
async function samples(data: ArrayBuffer, rate: number): Promise<Float32Array> {
  const buffer = await new OfflineAudioContext(1, 1, rate).decodeAudioData(data.slice(0));
  return buffer.getChannelData(0);
}

/** A verse's reading, and how many seconds into it the verse starts. */
interface Piece {
  data: ArrayBuffer;
  skip: number;
}

const layouts = new Map<string, Promise<Layout>>();

function layoutOf(file: string): Promise<Layout> {
  let found = layouts.get(file);
  if (!found) {
    found = load(file, [0, START]).then(layout);
    layouts.set(file, found);
    found.catch(() => layouts.delete(file)); // So that the next try asks again.
  }
  return found;
}

/** Asks for the start of a chapter's reading before it is needed, so that its first verse is heard sooner. */
export function expect(verse: Verse) {
  for (const { file, end } of verse.readings) if (end !== undefined) layoutOf(file).catch(() => {});
}

/** The Greek readings hold a whole chapter each, about ten megabytes, so only the verse's part is read. */
async function piece({ file, start = 0, end }: Recording): Promise<Piece> {
  if (end === undefined) return { data: await load(file), skip: 0 };
  const found = await layoutOf(file);
  const bytes = range(found, start, end);
  return trim(await load(file, bytes), bytes[0], found, start);
}

/** A verse's part of its reading, at a chosen rate. */
async function part({ data, skip }: Piece, { start = 0, end }: Recording, rate: number): Promise<Float32Array> {
  const sound = await samples(data, rate);
  return end === undefined ? sound : sound.subarray(Math.round(skip * rate), Math.round((skip + end - start) * rate));
}

/** Each word's own recording. Words share files, so each file is read once. */
async function wordSamples(words: Word[], rate: number): Promise<(Float32Array | null)[]> {
  const files = new Map<string, Promise<Float32Array>>();
  return Promise.all(words.map(async ({ audio }) => {
    if (!audio) return null;
    if (!files.has(audio.file)) files.set(audio.file, load(audio.file).then((data) => samples(data, rate)));
    const all = await files.get(audio.file)!;
    return all.subarray(Math.floor((audio.start ?? 0) * rate), audio.end === undefined ? undefined : Math.ceil(audio.end * rate));
  }));
}

function join(parts: Float32Array[]): Float32Array {
  const whole = new Float32Array(parts.reduce((sum, p) => sum + p.length, 0));
  let at = 0;
  for (const p of parts) {
    whole.set(p, at);
    at += p.length;
  }
  return whole;
}

function wav(sound: Float32Array, rate: number): Blob {
  const view = new DataView(new ArrayBuffer(44 + sound.length * 2));
  const text = (at: number, value: string) => [...value].forEach((c, i) => view.setUint8(at + i, c.charCodeAt(0)));
  text(0, 'RIFF');
  view.setUint32(4, 36 + sound.length * 2, true);
  text(8, 'WAVEfmt ');
  view.setUint32(16, 16, true);
  view.setUint16(20, 1, true); // PCM
  view.setUint16(22, 1, true); // mono
  view.setUint32(24, rate, true);
  view.setUint32(28, rate * 2, true);
  view.setUint16(32, 2, true);
  view.setUint16(34, 16, true);
  text(36, 'data');
  view.setUint32(40, sound.length * 2, true);
  sound.forEach((s, i) => view.setInt16(44 + i * 2, Math.max(-1, Math.min(1, s)) * 0x7fff, true));
  return new Blob([view], { type: 'audio/wav' });
}

/** The words one after another, with a longer pause at the middle of the verse. */
async function assemble(words: Word[]): Promise<{ blob: Blob; starts: number[] }> {
  const rate = 44_100;
  const sounds = await wordSamples(words, rate);
  const parts: Float32Array[] = [];
  let at = 0;
  const starts = sounds.map((sound, i) => {
    if (!sound) return Infinity;
    const start = at;
    const { text, translit } = words[i]!;
    const pause = text.includes('\u0591') || /[.·;,]$/.test(text) ? 0.45 : translit.endsWith('-') ? 0.02 : 0.12;
    const silence = new Float32Array(Math.round(pause * rate));
    parts.push(sound, silence);
    at += (sound.length + silence.length) / rate;
    return start;
  });
  return { blob: wav(join(parts), rate), starts };
}

const KEY = 'speed';

class Reading {
  /** The verse that is loaded, or being loaded. */
  verse = $state('');
  playing = $state(false);
  /** Its recording is being read, or downloaded if this is the first time. */
  loading = $state(false);
  time = $state(0);
  duration = $state(0);
  speed = $state(speeds.find(([s]) => String(s) === localStorage.getItem(KEY))?.[0] ?? 1);
  /** When each word starts. Empty until it has been worked out. */
  private starts = $state.raw<number[]>([]);
  private audio = new Audio();

  constructor() {
    this.audio.preservesPitch = true;
    this.audio.addEventListener('durationchange', () => (this.duration = this.audio.duration || 0));
    this.audio.addEventListener('pause', () => (this.playing = false));
    this.audio.addEventListener('ended', () => this.seek(0));
  }

  /** The position in the verse of the word being said, from 0. */
  get word(): number | undefined {
    if (!this.playing && !this.time) return undefined;
    let found: number | undefined;
    this.starts.forEach((start, i) => {
      if (start <= this.time + 0.03 && (found === undefined || start >= this.starts[found]!)) found = i;
    });
    return found;
  }

  setSpeed(speed: number) {
    this.speed = this.audio.playbackRate = speed;
    localStorage.setItem(KEY, String(speed));
  }

  seek(time: number) {
    this.time = this.audio.currentTime = time;
  }

  pause() {
    this.audio.pause();
  }

  /** Forgets the verse, for example when another one is opened. */
  stop() {
    stopWord();
    this.audio.pause();
    URL.revokeObjectURL(this.audio.src);
    this.audio.removeAttribute('src');
    this.verse = '';
    this.playing = this.loading = false;
    this.time = this.duration = 0;
    this.starts = [];
  }

  /** Reads the verse from its words, for example while its recording is still being downloaded. */
  async byWords(verse: Verse) {
    this.stop();
    await this.toggle(verse, true);
  }

  async toggle(verse: Verse, byWords = false) {
    stopWord();
    if (this.playing) {
      this.playing = false;
      return this.pause();
    }
    this.playing = true;
    const worked = await study.run(async () => {
      if (this.verse !== verse.id) {
        this.loading = true;
        await this.load(verse, byWords).finally(() => {
          if (this.verse === verse.id) this.loading = false;
        });
      }
      // Stopped, or another verse was opened, while this one was loading.
      if (!this.playing || this.verse !== verse.id) return;
      this.audio.playbackRate = this.speed;
      await this.audio.play();
      this.follow();
    });
    if (!worked) this.stop();
  }

  private async load(verse: Verse, byWords: boolean) {
    this.verse = verse.id;
    if (byWords || howRead(verse) === 'words') {
      const { blob, starts } = await assemble(verse.words);
      if (this.verse !== verse.id) return;
      this.audio.src = URL.createObjectURL(blob);
      this.starts = starts;
      return;
    }
    const files = await Promise.all(verse.readings.map(piece));
    if (this.verse !== verse.id || !this.playing || this.audio.src) return;
    const one = files.length === 1 && verse.readings[0]!.end === undefined;
    const blob = one
      ? new Blob([files[0]!.data], { type: 'audio/mpeg' })
      : wav(join(await Promise.all(files.map((f, i) => part(f, verse.readings[i]!, 44_100)))), 44_100);
    if (this.verse !== verse.id) return;
    this.audio.src = URL.createObjectURL(blob);
    // The reading can start before its words are found. Without them it only lacks the pointer.
    this.find(verse, files).catch(() => {});
  }

  private async find(verse: Verse, files: Piece[]) {
    const [parts, words] = await Promise.all([
      Promise.all(files.map((f, i) => part(f, verse.readings[i]!, RATE))),
      wordSamples(verse.words, RATE),
    ]);
    const starts = align(join(parts), words);
    if (this.verse === verse.id) this.starts = starts;
  }

  private follow = () => {
    if (!this.playing) return;
    this.time = this.audio.currentTime;
    requestAnimationFrame(this.follow);
  };
}

export const reading = new Reading();
