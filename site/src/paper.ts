/** Everything drawn on the scroll and the cards. */
import * as THREE from 'three';
import verses from './verses.json';

type Draw = (c: CanvasRenderingContext2D, width: number, height: number) => void;

function texture(width: number, height: number, draw: Draw, colour = true): THREE.CanvasTexture {
  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  draw(canvas.getContext('2d')!, width, height);
  const result = new THREE.CanvasTexture(canvas);
  if (colour) result.colorSpace = THREE.SRGBColorSpace;
  result.anisotropy = 8;
  return result;
}

const styles = {
  he: { font: "'Ezra SIL'", size: 62, line: 1.5, rtl: true },
  ar: { font: 'Amiri', size: 54, line: 1.72, rtl: true },
  grc: { font: "'Gentium Plus'", size: 52, line: 1.5, rtl: false },
};
export type Language = keyof typeof styles;

/** Verses as they stand on a page: dark ink on nothing, with the first word larger. The second page goes on where the first ended. */
export function ink(language: Language, verse: keyof typeof verses, page = 0): THREE.CanvasTexture {
  return texture(1280, 1120, (c, w, h) => {
    const { font, size: normal, line, rtl } = styles[language], size = normal * (verse === 'john' ? 1.95 : 1.5);
    const [left, right] = [70, w - 70];
    c.direction = rtl ? 'rtl' : 'ltr';
    c.textAlign = rtl ? 'right' : 'left';
    c.fillStyle = '#2a1708';
    const top = verse === 'john' ? 220 : 190;
    let y = top, x = rtl ? right : left, at = 0;
    verses[verse].text.join(' ').split(' ').forEach((word, i) => {
      const scale = i === 0 ? 1.45 : 1;
      c.font = `${size * scale}px ${font}`;
      const wide = c.measureText(word).width;
      if (rtl ? x - wide < left : x + wide > right) {
        y += size * line * 1.02;
        x = rtl ? right : left;
      }
      if (y >= h - 130 && at < page) [at, y] = [at + 1, top];
      c.globalAlpha = 0.8 + Math.random() * 0.2; // A pen doesn't write evenly.
      if (at === page && y < h - 70) c.fillText(word, x, y);
      x += (wide + size * 0.3) * (rtl ? -1 : 1);
    });
  });
}

export const words: { text: string; language: 'he' | 'grc'; english: string; arabic: string; picture: string; wait: [string, string] }[] = [
  { text: 'רֹאשׁ', language: 'he', english: 'head', arabic: 'رَأْس', picture: '0d35c1c26d86295d', wait: ['10 minutes', '١٠ دقائق'] },
  { text: 'λόγος', language: 'grc', english: 'word', arabic: 'الْكَلِمَة', picture: '35a9c8ad6a9fe07d', wait: ['1 day', 'يوم'] },
  { text: 'שָׁמַיִם', language: 'he', english: 'heaven', arabic: 'سَمَاء', picture: 'ef363648fb4c2f53', wait: ['3 days', '٣ أيام'] },
  { text: 'φῶς', language: 'grc', english: 'light', arabic: 'النُّور', picture: '2db23175b4903a71', wait: ['8 days', '٨ أيام'] },
  { text: 'מַיִם', language: 'he', english: 'water', arabic: 'مَاء', picture: 'f981dca30a7ff5ab', wait: ['3 weeks', '٣ أسابيع'] },
  { text: 'ζωή', language: 'grc', english: 'life', arabic: 'الْحَيَاة', picture: 'f51a860ada4d036e', wait: ['2 months', 'شهران'] },
  { text: 'מֶלֶךְ', language: 'he', english: 'king', arabic: 'مَلِك', picture: 'a8cedf81e3c6b465', wait: ['5 months', '٥ أشهر'] },
];

const image = (file: string) =>
  new Promise<HTMLImageElement>((resolve, reject) => {
    const img = new Image();
    img.onload = () => resolve(img);
    img.onerror = reject;
    img.src = `./pictures/${file}.webp`;
  });

/** A card's two sides: the word, then its picture, meaning and next review. */
export async function card(word: (typeof words)[number], arabic: boolean) {
  const picture = await image(word.picture);
  const base = (fill: string, draw: Draw) =>
    texture(480, 640, (c, w, h) => { c.fillStyle = fill; c.fillRect(0, 0, w, h); c.textAlign = 'center'; draw(c, w, h); });
  const { font, rtl } = styles[word.language];
  return {
    front: base('#ffffff', (c, w, h) => {
      c.direction = rtl ? 'rtl' : 'ltr';
      c.fillStyle = '#152036';
      c.font = `${rtl ? 168 : 142}px ${font}`;
      c.fillText(word.text, w / 2, h * 0.56);
      c.fillStyle = '#23509b';
      c.fillRect(w / 2 - 34, h * 0.72, 68, 6);
    }),
    back: base('#ffffff', (c, w, h) => {
      c.drawImage(picture, w / 2 - 110, 62, 220, 220);
      c.direction = 'rtl';
      c.fillStyle = '#152036';
      c.font = '82px Amiri';
      c.fillText(word.arabic, w / 2, 388);
      c.direction = 'ltr';
      c.font = "600 40px 'Alexandria Variable'";
      c.fillText(word.english, w / 2, 458);
      c.fillStyle = '#fdf1d0';
      c.beginPath(); c.roundRect(w / 2 - 165, 506, 330, 72, 36); c.fill();
      c.fillStyle = '#6b4a00';
      c.direction = arabic ? 'rtl' : 'ltr';
      c.font = "600 32px 'Alexandria Variable'";
      c.fillText(word.wait[arabic ? 1 : 0], w / 2, 554);
    }),
  };
}

/** The fonts have to arrive before anything is drawn with them. */
export const fontsReady = () =>
  Promise.all([
    document.fonts.load("60px 'Ezra SIL'", 'בְּ'), document.fonts.load('60px Amiri', 'ذِك'), document.fonts.load('700 60px Amiri', 'ذِك'),
    document.fonts.load("60px 'Gentium Plus'", 'ἐλ'), document.fonts.load("600 60px 'Alexandria Variable'", 'Aي٣'),
  ]);
