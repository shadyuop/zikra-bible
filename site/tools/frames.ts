/**
 * Joins the videos in `video` into the numbered pictures that the page shows as the reader scrolls. Each shot begins with
 * the picture that the one before it ended with. Run it on a Mac with `bun run frames` after changing a video.
 */
import { $ } from 'bun';
import { mkdir, mkdtemp, readdir, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import sharp from 'sharp';

/** The movement happens in the first seconds of a shot, so most of its pictures come from there. */
const shots = [
  { file: '1-open', moving: 4, quick: 60, slow: 16 },
  { file: '2-light', moving: 4.6, quick: 60, slow: 24 },
  { file: '4-codex', moving: 8.2, quick: 82, slow: 6 },
  { file: '5-pages', moving: 6.4, quick: 64, slow: 24 },
];
/** The page shows every second picture, and none after this one. */
const step = 2, last = 324;
const length = 9.95, out = 'public/scroll', work = await mkdtemp(join(tmpdir(), 'frames-'));
await $`swiftc -O tools/frames.swift -o ${join(work, 'frames')}`.quiet();
await rm(out, { recursive: true, force: true });
await mkdir(out, { recursive: true });
let number = 0;
const ends: number[] = [];
await Promise.all(shots.map(async ({ file, moving, quick, slow }) => {
  const first = number;
  number += quick + slow;
  ends.push(first + quick, number - 1);
  const times = [...Array.from({ length: quick }, (_, i) => (moving * i) / quick), ...Array.from({ length: slow }, (_, i) => moving + ((length - moving) * i) / (slow - 1))];
  const folder = join(work, file);
  await mkdir(folder);
  await $`${join(work, 'frames')} video/${file}.mp4 ${folder} ${times}`;
  for (const [i, name] of (await readdir(folder)).sort().entries()) {
    if ((first + i) % step || first + i > last) continue;
    await sharp(join(folder, name)).resize(1600).webp({ quality: 70, effort: 4 }).toFile(join(out, `${String(first + i).padStart(3, '0')}.webp`));
  }
}));
await rm(work, { recursive: true });
console.log(`${number} pictures; each shot's movement and end: ${ends.join(', ')}`);
