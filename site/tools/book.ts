/** Makes the picture behind the downloads: the open codex by lamplight, out of focus. Run it on a Mac with `bun run book`. */
import { $ } from 'bun';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import sharp from 'sharp';

const width = 1280, height = 720, night = [12, 22, 48], lamp = [255, 178, 88];
const work = await mkdtemp(join(tmpdir(), 'book-'));
await $`swiftc -O tools/frames.swift -o ${join(work, 'frames')}`.quiet();
await $`${join(work, 'frames')} video/4-codex.mp4 ${work} 6.26`;
const whole = await sharp(join(work, '000.png')).resize(1920, 1080).png().toBuffer();
const taken = await sharp(whole).extract({ left: 240, top: 200, width: 1520, height: 855 }).resize(width, height).blur(2.6).removeAlpha().raw().toBuffer();
const made = Buffer.alloc(taken.length);
for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
  const part = Math.max(0, 1 - Math.hypot((x / width - 0.56) / 0.52, (y / height - 0.5) / 0.52)), light = part * part * (3 - 2 * part), i = (y * width + x) * 3;
  const bright = (taken[i]! * 0.3 + taken[i + 1]! * 0.59 + taken[i + 2]! * 0.11) / 255;
  // The pages stay dim, so that the letters on them can shine.
  for (let k = 0; k < 3; k++) made[i + k] = Math.min(255, night[k]! * (1 - Math.min(light * 0.9, 1) * (1 - bright * 0.6)) + lamp[k]! * light * bright ** 3.4 * 0.85 + Math.random());
}
await sharp(made, { raw: { width, height, channels: 3 } }).webp({ quality: 82 }).toFile('public/book.webp');
await rm(work, { recursive: true });
