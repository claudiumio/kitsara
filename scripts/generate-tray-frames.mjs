// Gera os quadros do ícone do menu bar a partir do logo oficial (raposa sem o fundo).
// Saída: src-tauri/icons/tray/*.bin (RGBA 36x36) e public/tray/*.png (36x36, usados no preview das Configurações).
// Uso: bun scripts/generate-tray-frames.mjs
// Opcional: TRAY_PREVIEW=/caminho/folha.png bun scripts/generate-tray-frames.mjs
import {
  mkdirSync,
  mkdtempSync,
  writeFileSync,
  rmSync,
  readFileSync,
  readdirSync,
  unlinkSync,
  existsSync,
} from "node:fs";
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { tmpdir } from "node:os";
import { fileURLToPath } from "node:url";

const root = join(fileURLToPath(new URL(".", import.meta.url)), "..");
const SRC = join(root, "src-tauri/icons/kitsara-source.png");
const outBin = join(root, "src-tauri/icons/tray");
const outPng = join(root, "public/tray");
const MAGICK = "/opt/homebrew/bin/magick";
const RSVG = "/opt/homebrew/bin/rsvg-convert";
const TRAY = 36;

mkdirSync(outBin, { recursive: true });
mkdirSync(outPng, { recursive: true });
const tmp = mkdtempSync(join(tmpdir(), "kitsara-tray-"));

function run(cmd, args) {
  const res = spawnSync(cmd, args, { encoding: "utf8", maxBuffer: 1 << 28 });
  if (res.status !== 0) throw new Error(cmd + " falhou: " + (res.stderr || res.stdout));
  return res.stdout;
}

// ---- 1. Extrai a raposa do logo, sem o squircle de fundo ----
const W = 1024;
const H = 1024;
const N = W * H;
run(MAGICK, [SRC, "-depth", "8", "rgba:" + join(tmp, "src.raw")]);
const src = readFileSync(join(tmp, "src.raw"));
const wall = new Uint8Array(N);
const pix = (x, y) => {
  const i = (y * W + x) * 4;
  return [src[i], src[i + 1], src[i + 2], src[i + 3]];
};

for (let y = 0; y < H; y++) {
  for (let x = 0; x < W; x++) {
    const [r, g, b, a] = pix(x, y);
    if (a > 64 && r > 120 && r - g > 45 && b < 150) wall[y * W + x] = 1;
  }
}

// No logo, o creme da máscara encontra o fundo por três aberturas (queixo e laterais na altura dos olhos).
// Fechamos as três com "parede" para o flood fill não vazar para dentro da máscara.
for (let x = 481; x <= 545; x++) {
  const t = (x - 481) / (545 - 481);
  const yEnd = 837 + 11 * Math.sin(Math.PI * t);
  for (let y = 826; y <= Math.ceil(yEnd); y++) wall[y * W + x] = 1;
}
for (let y = 608; y <= 642; y++) {
  for (let x = 238; x <= 252; x++) wall[y * W + x] = 1;
  for (let x = 780; x <= 789; x++) wall[y * W + x] = 1;
}

// Engrossa o contorno vermelho em 2 px para o antialias não abrir caminho para o flood fill.
{
  const thick = new Uint8Array(wall);
  for (let y = 2; y < H - 2; y++) {
    for (let x = 2; x < W - 2; x++) {
      if (!wall[y * W + x]) continue;
      for (let oy = -2; oy <= 2; oy++) {
        for (let ox = -2; ox <= 2; ox++) thick[(y + oy) * W + (x + ox)] = 1;
      }
    }
  }
  wall.set(thick);
}

const reach = new Uint8Array(N);
const stack = [];
for (let x = 0; x < W; x++) stack.push(x, (H - 1) * W + x);
for (let y = 0; y < H; y++) stack.push(y * W, y * W + W - 1);
while (stack.length) {
  const i = stack.pop();
  if (reach[i] || wall[i]) continue;
  reach[i] = 1;
  const x = i % W;
  const y = (i / W) | 0;
  if (x > 0) stack.push(i - 1);
  if (x < W - 1) stack.push(i + 1);
  if (y > 0) stack.push(i - W);
  if (y < H - 1) stack.push(i + W);
}

const EYES = [
  [401, 625],
  [626, 625],
];
const base = Buffer.alloc(N * 4);
let insideCount = 0;
for (let y = 0; y < H; y++) {
  for (let x = 0; x < W; x++) {
    const i = y * W + x;
    if (reach[i]) continue;
    insideCount++;
    let [r, g, b] = pix(x, y);
    // Apaga os olhos originais; eles são redesenhados em SVG para piscar, olhar para os lados e arregalar.
    for (const [ex, ey] of EYES) {
      const dx = x - ex;
      const dy = y - ey;
      if (dx * dx + dy * dy < 26 * 26) {
        r = 248;
        g = 239;
        b = 224;
      }
    }
    base[i * 4] = r;
    base[i * 4 + 1] = g;
    base[i * 4 + 2] = b;
    base[i * 4 + 3] = 255;
  }
}
writeFileSync(join(tmp, "base.raw"), base);
const basePng = join(tmp, "base.png");
run(MAGICK, ["-size", W + "x" + H, "-depth", "8", "rgba:" + join(tmp, "base.raw"), "PNG32:" + basePng]);
const base64 = readFileSync(basePng).toString("base64");

// Sanidade: máscara e nariz opacos, fundo transparente.
const checkPx = (x, y) => {
  const i = (y * W + x) * 4;
  return [base[i], base[i + 1], base[i + 2], base[i + 3]].join(",");
};
if (insideCount < 200000) throw new Error("extração suspeita: insideCount=" + insideCount);
if (checkPx(300, 600) !== "248,239,224,255") throw new Error("máscara não ficou opaca: " + checkPx(300, 600));
if (checkPx(512, 778) !== "42,21,16,255") throw new Error("nariz não ficou opaco: " + checkPx(512, 778));
if (checkPx(100, 100) !== "0,0,0,0") throw new Error("fundo não ficou transparente: " + checkPx(100, 100));

// ---- 2. Animação: raposa em repouso, olhando para o lado, ofegante, tremendo ----
const TAU = Math.PI * 2;
const CX = 513.5;
const CY = 538;
const EYE_R = 19.5;
const STATES = {
  normal: { frames: 12, ms: 150 },
  warm: { frames: 10, ms: 110 },
  hot: { frames: 8, ms: 95 },
  critical: { frames: 8, ms: 75 },
};
const clamp01 = (v) => Math.max(0, Math.min(1, v));
const smooth = (v) => {
  v = clamp01(v);
  return v * v * (3 - 2 * v);
};

function drop(x, y, scale, opacity, rotate = 0) {
  if (opacity <= 0.005) return "";
  return (
    '<path d="M0 -34 C 16 -12 28 2 28 18 A28 28 0 1 1 -28 18 C -28 2 -16 -12 0 -34 Z" transform="translate(' +
    x.toFixed(1) + " " + y.toFixed(1) + ") rotate(" + rotate + ") scale(" + scale +
    ')" fill="#8FD0EF" stroke="#1E2A33" stroke-width="12" stroke-linejoin="round" opacity="' + opacity.toFixed(2) + '"/>'
  );
}
function halo(r, color, opacity) {
  if (opacity <= 0.005) return "";
  return (
    '<defs><radialGradient id="halo" cx="50%" cy="50%" r="50%">' +
    '<stop offset="0" stop-color="' + color + '" stop-opacity="' + (opacity * 0.95).toFixed(2) + '"/>' +
    '<stop offset="0.5" stop-color="' + color + '" stop-opacity="' + (opacity * 0.5).toFixed(2) + '"/>' +
    '<stop offset="1" stop-color="' + color + '" stop-opacity="0"/>' +
    '</radialGradient></defs><circle cx="513" cy="528" r="' + r + '" fill="url(#halo)"/>'
  );
}

function params(state, i) {
  const p = { dx: 0, dy: 0, rot: 0, sx: 1, sy: 1, ex: 0, ey: 0, eyeW: EYE_R, eyeH: EYE_R, blink: false, drops: [], halo: null };
  if (state === "normal") {
    // Respiração lenta de 1,8 s e uma piscada por volta.
    const ph = (TAU * i) / 12;
    const b = Math.sin(ph);
    p.sx = 1 + 0.006 * b;
    p.sy = 1 + 0.024 * b;
    p.dy = -5 * b;
    p.rot = 0.65 * Math.sin(ph + 0.6);
    if (i === 7) p.eyeH = 7;
    if (i === 8) p.blink = true;
    if (i === 9) p.eyeH = 9;
  } else if (state === "warm") {
    // Balança devagar e olha para os lados; halo âmbar discreto.
    const ph = (TAU * i) / 10;
    p.rot = 1.9 * Math.sin(ph);
    p.dx = 8 * Math.sin(ph);
    p.dy = -4 * Math.cos(ph * 2 + 0.4);
    p.ex = 18 * Math.sin(ph);
    p.ey = 3.5 * Math.cos(ph);
    p.sx = 1 + 0.006 * Math.cos(ph * 2);
    p.sy = 1 + 0.008 * Math.cos(ph * 2);
    p.halo = { color: "#E3A152", opacity: 0.16 + 0.08 * (0.5 + 0.5 * Math.sin(ph * 2)), r: 350 };
  } else if (state === "hot") {
    // Ofego curto (0,76 s), olhos semicerrados, duas gotas de suor caindo pelas laterais.
    const ph = (TAU * i) / 8;
    const pant = 0.5 - 0.5 * Math.cos(2 * ph);
    p.sy = 1 - 0.026 * pant;
    p.sx = 1 + 0.014 * pant;
    p.dy = 7 * pant;
    p.rot = 1.1 * Math.sin(ph);
    p.eyeW = 20.5;
    p.eyeH = 12.5;
    p.ey = 2;
    const t = i / 8;
    p.drops.push(drop(816 - 4 * t, 318 + 310 * t, 0.82, smooth(t / 0.18) * (1 - smooth((t - 0.72) / 0.28))));
    const t2 = (t + 0.5) % 1;
    p.drops.push(drop(210 + 4 * t2, 318 + 310 * t2, 0.78, smooth(t2 / 0.18) * (1 - smooth((t2 - 0.72) / 0.28))));
    p.halo = { color: "#F08A4B", opacity: 0.16 + 0.1 * (0.5 + 0.5 * Math.sin(2 * ph)), r: 355 };
  } else {
    // Tremor rápido (0,6 s), olhos arregalados, gotas voando para fora e halo vermelho pulsando.
    const ph = (TAU * i) / 8;
    const shake = Math.sin(2 * ph);
    p.dx = 20 * shake;
    p.dy = -4 * Math.abs(shake) + 2;
    p.rot = 1.5 * shake;
    p.sy = 1 + 0.01 * Math.cos(2 * ph);
    p.eyeW = 22.5;
    p.eyeH = 23.5;
    const t = i / 8;
    p.drops.push(drop(796 + 46 * t, 290 + 330 * t, 0.8, smooth(t / 0.14) * (1 - smooth((t - 0.68) / 0.32)), 18 * t));
    const t2 = (t + 0.5) % 1;
    p.drops.push(drop(232 - 44 * t2, 290 + 330 * t2, 0.76, smooth(t2 / 0.14) * (1 - smooth((t2 - 0.68) / 0.32)), -18 * t2));
    p.halo = { color: "#F04B2F", opacity: 0.3 + 0.16 * (0.5 + 0.5 * Math.sin(2 * ph + 1.2)), r: 360 };
  }
  return p;
}

function svg(state, i) {
  const p = params(state, i);
  let eyes;
  if (p.blink) {
    const y = 625 + p.ey;
    const lid = (cx) =>
      '<path d="M' + (cx - 21) + " " + (y + 1) + " Q" + cx + " " + (y + 10) + " " + (cx + 21) + " " + (y + 1) +
      '" fill="none" stroke="#2A1510" stroke-width="13" stroke-linecap="round"/>';
    eyes = lid(401 + p.ex) + lid(626 + p.ex);
  } else {
    eyes = [401, 626]
      .map((cx) => '<ellipse cx="' + (cx + p.ex) + '" cy="' + (625 + p.ey) + '" rx="' + p.eyeW + '" ry="' + p.eyeH + '" fill="#2A1510"/>')
      .join("");
  }
  const foxT =
    "translate(" + p.dx.toFixed(2) + " " + p.dy.toFixed(2) + ") translate(" + CX + " " + CY + ") rotate(" +
    p.rot.toFixed(3) + ") scale(" + p.sx.toFixed(4) + " " + p.sy.toFixed(4) + ") translate(" + -CX + " " + -CY + ")";
  // A raposa ocupa cerca de 2/3 do quadro (24 px de 36), com respiro ao redor para o halo e as gotas.
  // Renderizamos a 144x144 (4x) e reduzimos com Lanczos.
  return (
    '<svg xmlns="http://www.w3.org/2000/svg" width="144" height="144" viewBox="63.5 88 900 900">' +
    (p.halo ? halo(p.halo.r, p.halo.color, p.halo.opacity) : "") +
    '<g transform="' + foxT + '">' +
    '<image href="data:image/png;base64,' + base64 + '" x="0" y="0" width="1024" height="1024"/>' +
    eyes +
    "</g>" +
    p.drops.join("") +
    "</svg>"
  );
}

// ---- 3. Limpa quadros antigos e renderiza ----
const frameRe = new RegExp("^(normal|warm|hot|critical)-\\d+\\.(png|bin)$");
for (const dir of [outBin, outPng]) {
  for (const name of readdirSync(dir)) {
    if (frameRe.test(name)) unlinkSync(join(dir, name));
  }
}

const built = {};
for (const [state, cfg] of Object.entries(STATES)) {
  built[state] = [];
  for (let i = 0; i < cfg.frames; i++) {
    const svgPath = join(tmp, state + "-" + i + ".svg");
    const bigPng = join(tmp, state + "-" + i + ".png");
    const pngPath = join(outPng, state + "-" + i + ".png");
    const binPath = join(outBin, state + "-" + i + ".bin");
    writeFileSync(svgPath, svg(state, i));
    run(RSVG, ["-w", "144", "-h", "144", svgPath, "-o", bigPng]);
    run(MAGICK, [bigPng, "-filter", "Lanczos", "-resize", TRAY + "x" + TRAY, "-depth", "8", "PNG32:" + pngPath]);
    run(MAGICK, [pngPath, "-depth", "8", "rgba:" + binPath]);
    if (readFileSync(binPath).length !== TRAY * TRAY * 4) throw new Error("tamanho inesperado em " + binPath);
    built[state].push(pngPath);
  }
}

// Ícone estático do app (usado quando a raposa está desligada nas Configurações).
const appPng = join(tmp, "app.png");
run(MAGICK, [join(root, "src-tauri/icons/64x64.png"), "-filter", "Lanczos", "-resize", TRAY + "x" + TRAY, "-depth", "8", "PNG32:" + appPng]);
run(MAGICK, [appPng, "-depth", "8", "rgba:" + join(outBin, "app.bin")]);

// ---- 4. Folha de contato opcional ----
if (process.env.TRAY_PREVIEW) {
  const rows = [];
  for (const [state, cfg] of Object.entries(STATES)) {
    const row = join(tmp, "row-" + state + ".png");
    run(MAGICK, ["montage", ...built[state], "-tile", cfg.frames + "x1", "-geometry", "96x96+6+6", "-background", "#1d1a18", row]);
    rows.push(row);
  }
  run(MAGICK, [...rows, "-append", process.env.TRAY_PREVIEW]);
  console.log(process.env.TRAY_PREVIEW);
}

const counts = Object.entries(STATES).map(([s, c]) => s + " " + c.frames + "x" + c.ms + "ms").join(", ");
console.log("tray: " + counts + "; app.bin ok");
rmSync(tmp, { recursive: true, force: true });
