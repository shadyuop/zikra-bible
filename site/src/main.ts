import '@fontsource-variable/alexandria';
import '@fontsource/amiri/arabic-400.css';
import '@fontsource/amiri/arabic-700.css';
import '@fontsource/gentium-plus/greek-400.css';
import '@fontsource/gentium-plus/greek-ext-400.css';
import './style.css';
import { fontsReady } from './paper';
import { between, storyTime } from './story';

interface Release { tag: string; files: { name: string; url: string; size: number }[] }
declare const __RELEASE__: Release | null;

const root = document.documentElement;
const all = <T extends HTMLElement>(selector: string) => [...document.querySelectorAll<T>(selector)];

// --- Downloads
const endings: Record<string, string> = { windows: '.exe', mac: '.dmg', android: '.apk' };
for (const link of all<HTMLAnchorElement>('[data-file]')) {
  const file = __RELEASE__?.files.find((f) => f.name.endsWith(endings[link.dataset.file!]!));
  if (file) {
    link.href = file.url;
    for (const size of link.querySelectorAll('.size')) size.textContent = `${Math.round(file.size / 1e6)} MB`, size.before('· ');
  } else if (link.dataset.file === 'android') link.hidden = true;
}
all('.soon').forEach((e) => (e.hidden = !document.querySelector<HTMLElement>('[data-file=android]')!.hidden));
all('.version').forEach((e) => (e.textContent = __RELEASE__?.tag.replace(/^v/, '').replace('-', ' ').replace(/alpha\./, 'alpha ') ?? 'alpha'));
const system = /Android/.test(navigator.userAgent) ? 'android' : /Win/.test(navigator.userAgent) ? 'windows' : /Mac/.test(navigator.userAgent) ? 'mac' : '';
document.querySelector(`.files [data-file="${system}"]`)?.classList.add('yours');

// --- The scroll
const sections = all('.story > section'), captions = all('.say');
let redraw = () => {};
let dress = async (_arabic: boolean) => {};
let side = (_: 1 | -1) => {};

function speak(language: 'en' | 'ar') {
  root.lang = language;
  root.dir = language === 'ar' ? 'rtl' : 'ltr';
  document.title = language === 'ar' ? 'سِراج: الكتاب المقدّس بلغاته الأولى' : 'Sirag Bible: read it in its first languages';
  side(language === 'ar' ? -1 : 1);
  void dress(language === 'ar').then(() => redraw());
}
const saved = localStorage.getItem('language');
const first = saved === 'ar' || (!saved && navigator.language.startsWith('ar')) ? 'ar' : 'en';
document.querySelector('.language')!.addEventListener('click', () => {
  const next = root.lang === 'ar' ? 'en' : 'ar';
  localStorage.setItem('language', next);
  speak(next);
});

async function start() {
  await fontsReady();
  const { Scene } = await import('./scene');
  const canvas = document.querySelector('canvas')!, scene = new Scene(canvas);
  side = (s) => (scene.side = s);
  dress = async (arabic) => { await scene.dress(arabic); scene.warm(); };
  const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
  let time = storyTime(sections), before = 0, width = 0, height = 0;

  const draw = (now: number) => {
    const target = storyTime(sections), passed = Math.min((now - before) / 1000, 0.1);
    before = now;
    time = still ? target : time + (target - time) * (1 - Math.exp(-passed * 14));
    if (canvas.clientWidth !== width || canvas.clientHeight !== height) {
      [width, height] = [canvas.clientWidth, canvas.clientHeight];
      scene.resize(width, height);
    }
    captions.forEach((caption, i) => {
      const part = time - i;
      const last = i === sections.length - 1;
      const shown = (i === 0 ? 1 : between(part, 0.1, 0.26)) * (1 - between(part, i === 0 ? 0.5 : 0.82, i === 0 ? 0.72 : 0.96));
      caption.style.opacity = String(last && part > 0.5 ? 1 : shown);
      if (!still) caption.style.translate = `0 ${(i === 0 ? 0 : (1 - between(part, 0.1, 0.3)) * 3) - (last ? 0 : between(part, i === 0 ? 0.45 : 0.78, 1) * 4)}rem`;
      caption.style.visibility = shown < 0.01 && part < 0.5 || part > 1 ? 'hidden' : '';
    });
    scene.draw(time, now / 1000, still);
  };
  redraw = () => { time = storyTime(sections); draw(performance.now()); };
  const download = document.querySelector('.download')!;
  // Day comes with the codex, and night again at the end.
  const light = () => root.classList.toggle('day', storyTime(sections) > 3.02 && download.getBoundingClientRect().top > 70);
  addEventListener('scroll', light, { passive: true });
  light();
  const frame = (now: number) => {
    // Nothing to draw while the features cover the scroll.
    if (canvas.getBoundingClientRect().height && !root.classList.contains('covered')) draw(now);
    requestAnimationFrame(frame);
  };
  new IntersectionObserver(([e]) => root.classList.toggle('covered', !e!.isIntersecting)).observe(document.querySelector('.story')!);
  speak(first);
  await scene.load();
  draw(performance.now());
  root.classList.add('ready');
  requestAnimationFrame(frame);
  Object.assign(window, { redraw }); // For checking the page in a hidden window.
}

speak(first);
start().catch((error) => {
  console.error(error);
  root.classList.add('flat'); // No 3D on this computer: the words and downloads still work.
});
