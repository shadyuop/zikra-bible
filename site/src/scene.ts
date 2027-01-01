/**
 * The story: a scroll opens, its words rise out of it, and then the app does.
 *
 * The scroll is a video, kept as numbered pictures so that it follows the reader's scrolling in both directions. The
 * 3D camera sees the same space as the video: the picture is 16 units wide and 9 high, with its middle at 0, 0, 0.
 */
import * as THREE from 'three';
import { RoomEnvironment } from 'three/addons/environments/RoomEnvironment.js';
import { RoundedBoxGeometry } from 'three/addons/geometries/RoundedBoxGeometry.js';
import { SVGLoader } from 'three/addons/loaders/SVGLoader.js';
import letters from './letters.json';
import { card, ink, words } from './paper';
import { along, between, clamp, ease, mix, track } from './story';

type Letter = keyof typeof letters;

/** A word as a solid, centred on its own middle. One em is one unit. */
function solid(name: Letter, material: THREE.Material): THREE.Mesh {
  const { paths } = letters[name];
  const svg = new SVGLoader().parse(`<svg xmlns="http://www.w3.org/2000/svg">${paths.map((d) => `<path d="${d}"/>`).join('')}</svg>`);
  const shapes = svg.paths.flatMap((path) => SVGLoader.createShapes(path));
  const geometry = new THREE.ExtrudeGeometry(shapes, { depth: 9, bevelEnabled: true, bevelThickness: 1.6, bevelSize: 0.9, bevelSegments: 4, curveSegments: 10 });
  geometry.scale(0.01, -0.01, 0.01);
  // Turning it upside down turned its faces inside out.
  const index = geometry.getIndex(), position = geometry.getAttribute('position');
  if (!index) {
    for (const key of ['position', 'normal', 'uv']) {
      const a = geometry.getAttribute(key) as THREE.BufferAttribute;
      const size = a.itemSize, data = a.array as Float32Array;
      for (let i = 0; i < position.count; i += 3) {
        for (let k = 0; k < size; k++) {
          const [p, q] = [(i + 1) * size + k, (i + 2) * size + k];
          [data[p], data[q]] = [data[q]!, data[p]!];
        }
      }
    }
  }
  geometry.computeVertexNormals();
  geometry.center();
  const mesh = new THREE.Mesh(geometry, material);
  return mesh;
}

/** Pictures 0 to 75 open the scroll, 76 to 159 raise the light, 160 to 247 turn the scroll into a codex as day comes, and 248 to 335 bring out the glass. */
const FRAMES = 336;
/** The codex lies open here, and the film waits while John is written in it. */
const OPEN = 206;
/** Which picture belongs to each moment. At the end they run backwards, and the glass returns into the book. */
const FILM: [time: number, picture: number][] = [
  [0.08, 0], [0.92, 60], [1.5, 75], [1.56, 76], [2.02, 136], [2.84, 159], [2.88, 160], [3.34, OPEN], [3.78, OPEN], [4.05, 247], [4.07, 248],
  [4.48, 312], [5.9, 335], [6.0, 312], [6.36, 248], [6.38, 247], [6.62, 228], [7, 212],
];
/** The corners of the parchment when it has opened, from 0 to 1: top left, top right, bottom right, bottom left. */
const PARCHMENT = [[0.545, 0.305], [0.803, 0.312], [0.785, 0.728], [0.52, 0.708]] as const;
/** The edges of the codex's left and right page, each from its outer or inner side in reading order: points along the top, then along the bottom. */
const PAGES = [
  [[[0.268, 0.476], [0.335, 0.449], [0.415, 0.433], [0.462, 0.455], [0.488, 0.5]], [[0.268, 0.688], [0.34, 0.662], [0.43, 0.648], [0.49, 0.682], [0.532, 0.728]]],
  [[[0.496, 0.495], [0.53, 0.45], [0.568, 0.431], [0.65, 0.442], [0.722, 0.455]], [[0.55, 0.735], [0.592, 0.69], [0.64, 0.664], [0.73, 0.664], [0.818, 0.683]]],
] as const;
/** The middle of the open scroll, and of the light above it once it lies on the table. */
const MIDDLE = { x: 2.72, y: -0.1 }, ABOVE = { x: 2.05, y: 0.95 }, DAY = { x: 0.95, y: 0.7 };

const backdrop = {
  vertexShader: 'varying vec2 at; void main() { at = uv; gl_Position = vec4(position.xy, 1.0, 1.0); }',
  fragmentShader: /* glsl */ `
    varying vec2 at;
    uniform sampler2D map, next;
    uniform float between;
    uniform vec4 box; // Where the picture is on the screen: left, bottom, width, height.
    uniform float mirror, dim, time, fade, day, gap;
    float random(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
    void main() {
      vec2 p = (at - box.xy) / box.zw;
      vec2 q = vec2(mirror > 0.5 ? 1.0 - p.x : p.x, p.y);
      q = clamp(q, 0.002, 0.998);
      vec3 colour = mix(texture2D(map, q).rgb, texture2D(next, q).rgb, between);
      vec3 night = mix(vec3(0.012, 0.018, 0.035), vec3(0.925, 0.893, 0.84), day);
      float inside = smoothstep(0.0, 0.16, p.y) * smoothstep(1.0, 0.88, p.y);
      colour = mix(night, colour, mix(1.0, inside, fade) * mix(1.0, smoothstep(1.0, 0.72, p.y), gap) * step(0.0, p.y) * step(p.y, 1.0));
      // Where the picture ends inside the window, it fades into the night.
      float sides = mix(1.0, smoothstep(0.0, 0.12, p.x), smoothstep(0.0, 0.04, box.x)) * mix(1.0, smoothstep(1.0, 0.9, p.x), smoothstep(1.0, 0.96, box.x + box.z));
      colour = mix(night, colour, sides);
      colour *= dim;
      // A quiet place for the words by day, where a window stands behind them.
      float aside = mirror > 0.5 ? 1.0 - at.x : at.x;
      colour = mix(colour, night, 0.8 * day * (1.0 - fade) * smoothstep(0.52, 0.32, aside));
      colour += (random(at * 900.0 + fract(time)) - 0.5) * 0.012; // Hides bands of colour.
      gl_FragColor = vec4(colour, 1.0);
    }`,
};

/** Ink that is written as `reveal` goes from 0 to 1, still burning gold where the pen is. */
const writing = {
  vertexShader: 'varying vec2 at; void main() { at = uv; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }',
  fragmentShader: /* glsl */ `
    varying vec2 at;
    uniform sampler2D map;
    uniform float reveal, rtl, strength;
    void main() {
      vec4 ink = texture2D(map, at);
      float along = rtl > 0.5 ? 1.0 - at.x : at.x;
      float order = (1.0 - at.y) * 0.8 + along * 0.2;
      float front = reveal * 1.35;
      float written = smoothstep(front, front - 0.04, order);
      float hot = smoothstep(front - 0.3, front, order);
      vec3 colour = mix(ink.rgb / max(ink.a, 0.01), vec3(1.0, 0.62, 0.12), hot);
      gl_FragColor = vec4(colour, ink.a * written * strength);
    }`,
};

/** A soft round light, for glows and dust. */
function glowTexture() {
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = 128;
  const c = canvas.getContext('2d')!, g = c.createRadialGradient(64, 64, 0, 64, 64, 64);
  g.addColorStop(0, 'rgb(255 255 255 / 1)');
  g.addColorStop(0.35, 'rgb(255 255 255 / 0.32)');
  g.addColorStop(1, 'rgb(255 255 255 / 0)');
  c.fillStyle = g;
  c.fillRect(0, 0, 128, 128);
  return new THREE.CanvasTexture(canvas);
}

/** A picture of the app on a thin sheet of glass with round corners. */
function screen(file: string, width: number, height: number, radius: number) {
  const shape = new THREE.Shape();
  const [x, y] = [-width / 2, -height / 2];
  shape.moveTo(x + radius, y);
  shape.lineTo(x + width - radius, y); shape.absarc(x + width - radius, y + radius, radius, -Math.PI / 2, 0);
  shape.lineTo(x + width, y + height - radius); shape.absarc(x + width - radius, y + height - radius, radius, 0, Math.PI / 2);
  shape.lineTo(x + radius, y + height); shape.absarc(x + radius, y + height - radius, radius, Math.PI / 2, Math.PI);
  shape.lineTo(x, y + radius); shape.absarc(x + radius, y + radius, radius, Math.PI, Math.PI * 1.5);
  const face = new THREE.ShapeGeometry(shape, 16), at = face.getAttribute('position'), uv = face.getAttribute('uv');
  for (let i = 0; i < at.count; i++) uv.setXY(i, (at.getX(i) - x) / width, (at.getY(i) - y) / height);
  const map = new THREE.TextureLoader().load(file);
  map.colorSpace = THREE.SRGBColorSpace;
  map.anisotropy = 8;
  const group = new THREE.Group();
  const edge = new THREE.ExtrudeGeometry(shape, { depth: 0.06, bevelEnabled: true, bevelThickness: 0.02, bevelSize: 0.05, bevelSegments: 4, curveSegments: 16 });
  edge.translate(0, 0, -0.085);
  const body = new THREE.Mesh(edge, new THREE.MeshStandardMaterial({ color: '#c99a45', metalness: 1, roughness: 0.28 }));
  const front = new THREE.Mesh(face, new THREE.MeshBasicMaterial({ map, toneMapped: false, color: '#f2f2f2' }));
  front.position.z = 0.002;
  group.add(body, front);
  return group;
}

export class Scene {
  private readonly renderer: THREE.WebGLRenderer;
  private readonly scene = new THREE.Scene();
  private readonly camera = new THREE.PerspectiveCamera(26, 16 / 9, 0.1, 80);
  private readonly distance = 4.5 / Math.tan(THREE.MathUtils.degToRad(13));
  private readonly front = new THREE.Group();
  private readonly backdrop = new THREE.ShaderMaterial({
    ...backdrop, depthTest: false, depthWrite: false, toneMapped: false,
    uniforms: { map: { value: null }, next: { value: null }, between: { value: 0 }, box: { value: new THREE.Vector4() }, mirror: { value: 0 }, dim: { value: 1 }, time: { value: 0 }, fade: { value: 0 }, day: { value: 0 }, gap: { value: 0 } },
  });
  /** The picture of this moment and the one after it, which are blended. */
  private readonly video = [new THREE.Texture(), new THREE.Texture()];
  private readonly drawn = [-1, -1];
  private readonly frames: (HTMLImageElement | undefined)[] = new Array(FRAMES);
  private readonly inks: { mesh: THREE.Mesh; uniforms: Record<string, THREE.IUniform> }[];
  private readonly glow: THREE.Sprite;
  private readonly key = new THREE.DirectionalLight('#fff0d2', 1.5);
  private readonly dust: THREE.Points;
  private readonly dustStart: Float32Array;
  private readonly gold = new THREE.MeshStandardMaterial({ color: '#eba93a', metalness: 1, roughness: 0.27, emissive: '#7a3d00', emissiveIntensity: 0.38 });
  private readonly blue = new THREE.MeshStandardMaterial({ color: '#86aef5', metalness: 0.7, roughness: 0.27, emissive: '#17397f', emissiveIntensity: 0.5 });
  private readonly words: Record<Letter, THREE.Mesh>;
  private readonly links: THREE.Mesh[] = [];
  private readonly cards: { group: THREE.Group; front: THREE.MeshBasicMaterial; back: THREE.MeshBasicMaterial }[] = [];
  private readonly screens: THREE.Group[];
  /** Where the scroll is: 1 is right. The writing is on the other side. */
  side: 1 | -1 = 1;
  private pointer = new THREE.Vector2();
  private lean = new THREE.Vector2();
  /** How fast the reader scrolls, from -1 to 1. What floats leans with it. */
  private rush = 0;
  private last = 0;

  constructor(canvas: HTMLCanvasElement) {
    this.renderer = new THREE.WebGLRenderer({ canvas, antialias: true, powerPreference: 'high-performance' });
    this.renderer.toneMapping = THREE.ACESFilmicToneMapping;
    this.renderer.toneMappingExposure = 1;
    const room = new THREE.PMREMGenerator(this.renderer);
    this.scene.environment = room.fromScene(new RoomEnvironment(), 0.03).texture;
    this.scene.environmentIntensity = 0.55;

    for (const video of this.video) video.generateMipmaps = false, video.minFilter = THREE.LinearFilter;
    const back = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), this.backdrop);
    back.frustumCulled = false;
    back.renderOrder = -10;

    this.inks = ([['he', 'genesis', 0], ['grc', 'john', 0], ['grc', 'john', 1]] as const).map(([language, verse, page]) => {
      const uniforms = { map: { value: ink(language, verse, page) }, reveal: { value: 0 }, rtl: { value: language === 'he' ? 1 : 0 }, strength: { value: 1 } };
      const mesh = new THREE.Mesh(new THREE.BufferGeometry(), new THREE.ShaderMaterial({ ...writing, uniforms, transparent: true, depthWrite: false, side: THREE.DoubleSide }));
      mesh.renderOrder = -5;
      return { mesh, uniforms };
    });

    const soft = glowTexture();
    this.glow = new THREE.Sprite(new THREE.SpriteMaterial({ map: soft, color: '#ffae3d', blending: THREE.AdditiveBlending, transparent: true, depthWrite: false }));
    this.glow.renderOrder = -4;
    const count = 220;
    this.dustStart = new Float32Array(count * 4).map(() => Math.random());
    const points = new THREE.BufferGeometry();
    points.setAttribute('position', new THREE.BufferAttribute(new Float32Array(count * 3), 3));
    this.dust = new THREE.Points(points, new THREE.PointsMaterial({ map: soft, color: '#ffcf7a', size: 0.085, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending }));
    this.dust.frustumCulled = false;

    const arabic: Letter[] = ['badi', 'ra', 'hamza', 'sin'];
    this.words = Object.fromEntries(
      (Object.keys(letters) as Letter[]).map((name) => [name, solid(name, arabic.includes(name) ? this.blue : this.gold)]),
    ) as Record<Letter, THREE.Mesh>;
    for (let i = 0; i < 3; i++) this.links.push(new THREE.Mesh(new THREE.CylinderGeometry(0.014, 0.014, 1, 8), new THREE.MeshBasicMaterial({ color: '#ffe3a6', transparent: true })));

    const shape = new RoundedBoxGeometry(1.95, 2.6, 0.05, 4, 0.02);
    for (const _ of words) {
      const face = new THREE.MeshBasicMaterial({ toneMapped: false }), rear = face.clone(), group = new THREE.Group();
      const one = new THREE.Mesh(new THREE.PlaneGeometry(1.87, 2.5), face), other = new THREE.Mesh(new THREE.PlaneGeometry(1.87, 2.5), rear);
      one.position.z = 0.027;
      other.position.z = -0.027;
      other.rotation.y = Math.PI;
      group.add(new THREE.Mesh(shape, this.gold), one, other);
      this.cards.push({ group, front: face, back: rear });
    }
    this.screens = [screen('./app/read.jpg', 6.4, 4, 0.14), screen('./app/word.jpg', 1.8, 4, 0.24), screen('./app/cards.jpg', 1.7, 1.7 * (1500 / 693), 0.23)];

    this.key.position.set(3, 5, 8);
    this.front.add(...Object.values(this.words), ...this.links, ...this.cards.map((c) => c.group), ...this.screens);
    this.scene.add(back, ...this.inks.map((i) => i.mesh), this.glow, this.key, this.dust, this.front);
    addEventListener('pointermove', (e) => this.pointer.set(e.clientX / innerWidth - 0.5, e.clientY / innerHeight - 0.5));
  }

  /** The first and last pictures come first, then the ones between them, ever closer together. */
  async load(ready: () => void) {
    const order = [0, FRAMES - 1];
    for (let step = 16; step >= 1; step /= 2) for (let i = 0; i < FRAMES; i += step) if (!order.includes(i)) order.push(i);
    const get = (i: number) => new Promise<void>((resolve) => {
      const img = new Image();
      img.onload = async () => { await img.decode().catch(() => {}); this.frames[i] = img; if (Math.abs(i - this.wanted) < 17) ready(); resolve(); };
      img.onerror = () => resolve();
      img.src = `./scroll/${String(i).padStart(3, '0')}.webp`;
    });
    await get(0);
    const rest = order.slice(1);
    void Promise.all(Array.from({ length: 6 }, async () => { for (let i = rest.shift(); i !== undefined; i = rest.shift()) await get(i); }));
  }
  private wanted = 0;

  /** Draws the cards' faces in the page's language, and puts the writing on the right side's parchment. */
  async dress(arabic: boolean) {
    const [topLeft, topRight, bottomRight, bottomLeft] = PARCHMENT;
    const parchment = [[topLeft, topRight], [bottomLeft, bottomRight]], pages = this.side === 1 ? PAGES : [...PAGES].reverse();
    [parchment, ...pages].forEach((edges, n) => {
      // On the mirrored side the film is turned over, but the writing isn't.
      const [top, bottom] = edges.map((edge) => {
        const line = edge.map(([x, y]) => new THREE.Vector3((x! - 0.5) * 16 * this.side, (0.5 - y!) * 9, 0));
        return new THREE.CatmullRomCurve3(this.side === 1 ? line : line.reverse());
      }) as [THREE.CatmullRomCurve3, THREE.CatmullRomCurve3];
      const geometry = new THREE.PlaneGeometry(1, 1, 24, 8), at = geometry.getAttribute('position'), uv = geometry.getAttribute('uv');
      for (let i = 0; i < at.count; i++) {
        const { x, y } = top.getPoint(uv.getX(i)).lerp(bottom.getPoint(uv.getX(i)), 1 - uv.getY(i));
        at.setXYZ(i, x, y, 0);
      }
      const mesh = this.inks[n]!.mesh;
      mesh.geometry.dispose();
      mesh.geometry = geometry;
    });
    await Promise.all(words.map(async (word, i) => {
      const drawn = await card(word, arabic), { front, back } = this.cards[i]!;
      front.map?.dispose();
      back.map?.dispose();
      [front.map, back.map] = [drawn.front, drawn.back];
      front.needsUpdate = back.needsUpdate = true;
    }));
  }

  resize(width: number, height: number) {
    this.renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
    this.renderer.setSize(width, height, false);
  }

  draw(t: number, seconds: number, still: boolean) {
    const canvas = this.renderer.domElement, [W, H] = [canvas.width, canvas.height], wide = W > H * 1.1, float = still ? 0 : 1;

    const film = this.show(along(t, FILM));
    const open = clamp(film / 50), risen = clamp((film - 76) / 50);
    const day = between(film, 164, 182), codex = between(film, 168, 204);
    this.rush = mix(this.rush, clamp((t - this.last) * 30, -1, 1) * float, 0.12);
    this.last = t;
    this.lean.lerp(this.pointer, 0.06);

    // Where the picture is: over the whole window on a wide screen, and alone above the words on a tall one. It never stands quite still.
    const zoom = track(t, [[0, 1.02], [1.1, 1.03], [2, 1.09], [3, 1.03], [7, 1.03]]) + Math.sin(seconds * 0.22 * float) * 0.008 * float;
    const full = wide ? Math.min(Math.max(W, (H * 16) / 9), ((H * 16) / 9) * 1.14) : Math.min(W / 0.56, H * 1.04);
    const width = full * mix(1, wide ? 0.8 : 0.78, codex) * zoom, height = (width * 9) / 16;
    const focus = 0.5 + (this.side * (wide ? MIDDLE.x : mix(MIDDLE.x, 0.72, codex))) / 16;
    const night = this.side === 1 ? Math.max(W - width, W * 0.69 - width * focus) : Math.min(0, W * 0.31 - width * focus);
    const bright = this.side === 1 ? W * 1.04 - width : W * -0.04;
    const left = (wide ? mix(night, bright, codex) : W / 2 - width * focus) - this.lean.x * W * 0.012 * float;
    const top = (wide ? Math.max(mix((H - height) * 0.5, H - height * 0.985, codex), H - height) : H * 0.3 - height / 2) - this.lean.y * H * 0.008 * float;
    this.camera.position.set(0, 0, this.distance);
    this.camera.setViewOffset(width, height, -left, -top, W, H);

    const busy = between(t, 1.75, 2.1) * (1 - day);
    const u = this.backdrop.uniforms;
    u.box!.value.set(left / W, 1 - (top + height) / H, width / W, height / H);
    u.mirror!.value = this.side === 1 ? 0 : 1;
    u.dim!.value = mix(1, 0.78, busy);
    u.time!.value = seconds * float;
    u.fade!.value = wide ? 0 : 1;
    u.day!.value = day;
    u.gap!.value = wide ? clamp(top / H / 0.01) : 0;

    // Genesis is written on the scroll, and John in the codex.
    const write = (i: number, from: number, to: number, gone: number) => {
      const { uniforms, mesh } = this.inks[i]!;
      uniforms.reveal!.value = between(t, from, to);
      uniforms.strength!.value = 1 - between(t, gone - 0.05, gone);
      mesh.visible = t > from && t < gone;
    };
    write(0, 0.98, 1.36, 1.56);
    write(1, 3.34, 3.56, 3.78);
    write(2, 3.44, 3.66, 3.78);

    this.gold.color.set('#eba93a').lerp(new THREE.Color('#b06a10'), day);
    this.gold.emissiveIntensity = mix(0.38, 0.12, day);
    this.blue.color.set('#86aef5').lerp(new THREE.Color('#2a5cc0'), day);

    const middle = { x: mix(mix(MIDDLE.x, ABOVE.x, ease(risen)), DAY.x, codex) * this.side, y: mix(mix(MIDDLE.y, ABOVE.y, ease(risen)), DAY.y, codex) };
    this.glow.position.set(middle.x, middle.y, 0);
    this.glow.scale.setScalar(mix(5, 10, open));
    this.glow.material.opacity = open * (0.1 + 0.03 * Math.sin(seconds * 1.1 * float)) * (1 - day);

    this.front.position.set(middle.x, middle.y, 0);
    this.front.rotation.set(this.lean.y * 0.12 * float - this.rush * 0.3, this.lean.x * 0.2 * float, 0);
    this.key.position.x = (3 + this.lean.x * 6 * float) * this.side;

    this.moveDust(seconds * float, (0.2 + 0.5 * open) * (1 - day * 0.5), middle);
    this.moveWords(t, seconds * float);
    this.moveCards(t, seconds * float);
    this.moveScreens(t, seconds * float);
    this.renderer.render(this.scene, this.camera);
  }

  /** Shows the picture of this moment, blended with the next, and returns its number. */
  private show(film: number): number {
    this.wanted = Math.round(film);
    const near = (wanted: number) => {
      for (let away = 0; away < FRAMES; away++) for (const i of [wanted - away, wanted + away]) if (this.frames[i]) return i;
      return -1;
    };
    const pair = [near(Math.floor(film)), near(Math.min(Math.floor(film) + 1, FRAMES - 1))];
    if (pair[0] === this.drawn[1] && pair[1] !== pair[0]) this.video.reverse(), this.drawn.reverse();
    pair.forEach((i, n) => {
      if (i < 0 || i === this.drawn[n]) return;
      this.video[n]!.image = this.frames[i]!;
      this.video[n]!.needsUpdate = true;
      this.drawn[n] = i;
    });
    const u = this.backdrop.uniforms;
    [u.map!.value, u.next!.value] = this.video;
    u.between!.value = film - Math.floor(film);
    return film;
  }

  private moveDust(seconds: number, amount: number, middle: { x: number; y: number }) {
    const at = this.dust.geometry.getAttribute('position');
    for (let i = 0; i < at.count; i++) {
      const [a, b, c, d] = this.dustStart.subarray(i * 4, i * 4 + 4) as unknown as [number, number, number, number];
      const life = (a + seconds * (0.018 + d * 0.03)) % 1, spread = 0.7 + life * 1.4;
      at.setXYZ(i, middle.x + (b - 0.5) * 5 * spread + Math.sin(seconds * 0.4 + i) * 0.15, middle.y - 2.4 + life * 6, 0.2 + c * 4);
    }
    at.needsUpdate = true;
    (this.dust.material as THREE.PointsMaterial).opacity = clamp(amount) * 0.7;
  }

  /** `here` from 0 (still in the parchment) to 1 (standing in the air). */
  private place(name: Letter, here: number, x: number, y: number, z: number, size: number, turn: number, from: [number, number] = [0, 0]) {
    const mesh = this.words[name];
    mesh.visible = here > 0.004;
    if (!mesh.visible) return;
    mesh.position.set(mix(from[0], x, here), mix(from[1], y, here), mix(-0.3, z, here));
    mesh.scale.set(size * mix(0.3, 1, here), size * mix(0.3, 1, here), size * mix(0.02, 1, here));
    mesh.rotation.set(0, turn + (1 - here) * 0.9, 0);
  }

  private moveWords(t: number, seconds: number) {
    const sway = Math.sin(seconds * 0.6) * 0.13, bob = Math.sin(seconds * 0.9) * 0.06;
    // Genesis: the first word rises out of the parchment into the light.
    const first = between(t, 1.66, 2.0), split = between(t, 2.14, 2.42);
    this.place('bereshit', first * (1 - split), 0, 0.3 + bob, 1.6, 1.5, sway, [0.6, -2.4]);

    // Its root, letter for letter.
    const columns: [Letter, Letter][] = [['resh', 'ra'], ['alef', 'hamza'], ['shin', 'sin']];
    const leave = between(t, 2.84, 3.0);
    columns.forEach(([hebrew, arabic], i) => {
      const x = (1 - i) * 1.95, top = between(t, 2.18 + i * 0.05, 2.48 + i * 0.05) * (1 - leave), low = between(t, 2.32 + i * 0.07, 2.62 + i * 0.07) * (1 - leave);
      this.place(hebrew, top, x, 1.55 + bob, 1.6, 1.8, sway, [(1 - i) * 0.9, 0.3]);
      this.place(arabic, low, x, -0.75 - bob, 1.6, 1.8, -sway, [(1 - i) * 0.9, -2.5]);
      const link = this.links[i]!, on = between(t, 2.54 + i * 0.06, 2.7 + i * 0.06) * (1 - leave);
      link.visible = on > 0.01;
      link.position.set(x, 0.45, 1.6);
      link.scale.y = 0.5 * on + 0.001;
      (link.material as THREE.MeshBasicMaterial).opacity = on;
    });

    // John: the same beginning, in every language of the app.
    const gone = between(t, 3.76, 3.92);
    const rise = (name: Letter, start: number, x: number, y: number, size: number, turn: number) =>
      this.place(name, between(t, start, start + 0.24) * (1 - gone), x, y + bob, 1, size, turn, [0, -1.2]);
    rise('arche', 3.36, -0.2, 2.45, 1.25, sway);
    rise('badi', 3.44, 1.55, 1.0, 1.0, -sway);
    rise('hen', 3.5, -1.9, 1.0, 0.72, sway);

    // The name of the app stands over the book at the end.
    this.place('zikra', between(t, 6.4, 6.68), 0.3, 1.5 + bob, 1, 2.3, sway, [0.3, -1.6]);
  }

  private moveCards(t: number, seconds: number) {
    const turn = (t - 4.5) * 7.4;
    this.cards.forEach(({ group }, i) => {
      const out = between(t, 4.4 + i * 0.02, 4.58 + i * 0.02) * (1 - between(t, 4.98 + i * 0.01, 5.12 + i * 0.01));
      // They pass along an arc, and each turns over as it reaches the middle.
      const place = i - turn - 0.4, angle = place * 0.78;
      group.visible = out > 0.01 && Math.abs(angle) < 2.2;
      if (!group.visible) return;
      const x = Math.sin(angle) * 3.05 * this.side, z = Math.cos(angle) * 2.6 - 0.2, edge = 1 - between(Math.abs(angle), 0.82, 1.2);
      group.position.set(mix(x * 0.8, x, out), Math.sin(seconds * 0.8 + i) * 0.07, mix(-0.5, z, out));
      group.rotation.set(0, Math.PI * ease(0.5 - place * 1.5) + angle * 0.5 * this.side + (1 - out) * 1.5, 0);
      group.scale.setScalar(Math.max(mix(0.7, 1, out) * out * edge * 0.94, 0.001));
    });
  }

  private moveScreens(t: number, seconds: number) {
    const gone = between(t, 5.86, 6.04), s = this.side;
    const places = [[0, 0.35, 0.6, 0.12], [2.5, -0.55, 2.4, -0.28], [-2.3, -0.75, 2.5, 0.3]] as const;
    this.screens.forEach((group, i) => {
      const [x, y, z, turn] = places[i]!, out = between(t, 5.06 + i * 0.1, 5.4 + i * 0.1) * (1 - gone);
      group.visible = out > 0.01;
      if (!group.visible) return;
      group.position.set(mix(0, x * s, out), mix(-2, y + Math.sin(seconds * 0.7 + i * 2) * 0.06, out), mix(-0.6, z, out));
      group.rotation.set(mix(-0.5, 0, out), (turn + Math.sin(seconds * 0.5 + i) * 0.03) * s + (1 - out) * 1.2 * s, 0);
      group.scale.setScalar(Math.max(mix(0.06, 1, out), 0.001));
    });
  }
}
