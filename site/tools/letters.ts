/** Shapes the words that leave the page in 3D, and saves their outlines: bun run letters */
import { readFileSync, writeFileSync } from 'node:fs';
import * as hb from 'harfbuzzjs';
import wawoff2 from 'wawoff2';

const files = (family: string, ...names: string[]) => names.map((n) => `node_modules/@fontsource/${family}/files/${family}-${n}-normal.woff2`);
const fonts = {
  hebrew: ['../app/src/fonts/SILEOT.ttf'],
  coptic: ['../app/src/fonts/NotoSansCoptic-Regular.ttf'],
  greek: files('gentium-plus', 'greek-ext-700', 'greek-700', 'latin-700'),
  arabic: files('amiri', 'arabic-700', 'latin-700'),
};
type Script = keyof typeof fonts;

const words: [name: string, script: Script, text: string][] = [
  ['bereshit', 'hebrew', 'בְּרֵאשִׁית'],
  ['arche', 'greek', 'Ἐν ἀρχῇ'],
  ['badi', 'arabic', 'فِي الْبَدْءِ'],
  ['zikra', 'arabic', 'ذِكرى'],
  ['hen', 'coptic', 'ϧⲉⲛ ⲧ̀ⲁⲣⲭⲏ'],
  ['resh', 'hebrew', 'ר'], ['alef', 'hebrew', 'א'], ['shin', 'hebrew', 'שׁ'],
  ['ra', 'arabic', 'ر'], ['hamza', 'arabic', 'أ'], ['sin', 'arabic', 'س'],
];

async function load(file: string) {
  const bytes = readFileSync(file);
  const face = new hb.Face(new hb.Blob(new Uint8Array(file.endsWith('.ttf') ? bytes : await wawoff2.decompress(bytes)).buffer));
  return { font: new hb.Font(face), em: face.upem };
}

// One at a time: the font decoder can't be used twice at once.
const loaded = {} as Record<Script, Awaited<ReturnType<typeof load>>[]>;
for (const [script, list] of Object.entries(fonts) as [Script, string[]][]) {
  loaded[script] = [];
  for (const file of list) loaded[script].push(await load(file));
}

function shape(script: Script, text: string) {
  // A web font is split into files by character, so each run is shaped with the first file that has all of it.
  const covers = (i: number, s: string) => {
    const buffer = new hb.Buffer();
    buffer.addText(s);
    buffer.guessSegmentProperties();
    hb.shape(loaded[script][i]!.font, buffer);
    return buffer.getGlyphInfos().every((g: { codepoint: number }) => g.codepoint !== 0) ? buffer : undefined;
  };
  const pieces = covers(0, text) ? [text] : [...text.normalize('NFC')];
  let x = 0;
  const paths: string[] = [];
  for (const piece of pieces) {
    const i = loaded[script].findIndex((_, n) => covers(n, piece));
    if (i < 0) throw new Error(`No font for “${piece}”`);
    const { font, em } = loaded[script][i]!;
    const buffer = covers(i, piece)!;
    const places = buffer.getGlyphPositions();
    for (const [n, glyph] of buffer.getGlyphInfos().entries()) {
      const at = places[n]!;
      const dx = x + at.xOffset / em, dy = at.yOffset / em;
      // Absolute coordinates only: M, L, Q, C and Z. One em is 100 units, and y goes down as in SVG.
      let axis = 0;
      paths.push(
        font.glyphToPath(glyph.codepoint).replace(/[A-Z]|-?\d+(?:\.\d+)?/g, (part: string) => {
          if (/[A-Z]/.test(part)) { axis = 0; return part; }
          const value = (axis++ % 2 === 0 ? dx + Number(part) / em : -(dy + Number(part) / em)) * 100;
          return `${value.toFixed(2)} `;
        }),
      );
      x += at.xAdvance / em;
    }
  }
  return { width: +(x * 100).toFixed(2), paths: paths.filter(Boolean) };
}

const result = Object.fromEntries(words.map(([name, script, text]) => [name, { text, ...shape(script, text) }]));
writeFileSync('src/letters.json', JSON.stringify(result));
for (const [name, r] of Object.entries(result)) console.log(name, r.text, r.width, r.paths.length);
if (process.argv[2]) {
  let y = 0;
  const rows = Object.values(result).map((r) => `<g transform="translate(20 ${(y += 110)})">${r.paths.map((p) => `<path d="${p}"/>`).join('')}</g>`);
  writeFileSync(process.argv[2], `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 520 ${y + 60}">${rows.join('')}</svg>`);
}
process.exit(); // The decoder would keep the program open.
