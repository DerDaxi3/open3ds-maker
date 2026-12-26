// Generates application icons for src-tauri/icons/ as PNG files.
// Motif: two screens — a wide top screen and a smaller bottom screen,
// representing the mandatory dual-screen concept of Open3DS Maker.
// Usage: node scripts/generate-icons.mjs
import { deflateSync } from "node:zlib";
import { mkdirSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const __dirname = dirname(fileURLToPath(import.meta.url));
const outDir = join(__dirname, "../src-tauri/icons");
mkdirSync(outDir, { recursive: true });

// --- minimal PNG encoder (RGBA, 8-bit) ---
const crcTable = new Int32Array(256);
for (let n = 0; n < 256; n++) {
  let c = n;
  for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  crcTable[n] = c;
}
function crc32(buf) {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i++) c = crcTable[(c ^ buf[i]) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}
function chunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length);
  const typeBuf = Buffer.from(type, "ascii");
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(Buffer.concat([typeBuf, data])));
  return Buffer.concat([len, typeBuf, data, crc]);
}
function encodePng(width, height, rgba) {
  const signature = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(width, 0);
  ihdr.writeUInt32BE(height, 4);
  ihdr[8] = 8; // bit depth
  ihdr[9] = 6; // color type RGBA
  const raw = Buffer.alloc(height * (1 + width * 4));
  for (let y = 0; y < height; y++) {
    raw[y * (1 + width * 4)] = 0; // filter: none
    rgba.copy(raw, y * (1 + width * 4) + 1, y * width * 4, (y + 1) * width * 4);
  }
  const idat = deflateSync(raw, { level: 9 });
  return Buffer.concat([
    signature,
    chunk("IHDR", ihdr),
    chunk("IDAT", idat),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}

// --- icon drawing ---
function hexToRgba(hex) {
  const n = parseInt(hex.slice(1), 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255, 255];
}

function drawIcon(size) {
  const px = Buffer.alloc(size * size * 4);
  const bg = hexToRgba("#16213e");
  const topScreen = hexToRgba("#4cc9f0");
  const bottomScreen = hexToRgba("#ffd166");
  const play = hexToRgba("#16213e");

  const set = (x, y, c) => {
    if (x < 0 || y < 0 || x >= size || y >= size) return;
    const i = (y * size + x) * 4;
    px[i] = c[0];
    px[i + 1] = c[1];
    px[i + 2] = c[2];
    px[i + 3] = c[3];
  };
  const fillRect = (x0, y0, w, h, c) => {
    for (let y = y0; y < y0 + h; y++)
      for (let x = x0; x < x0 + w; x++) set(x, y, c);
  };

  // background
  fillRect(0, 0, size, size, bg);

  // top screen (wide, upper area)
  const margin = Math.round(size * 0.14);
  const topW = size - margin * 2;
  const topH = Math.round(size * 0.42);
  const topY = margin;
  fillRect(margin, topY, topW, topH, topScreen);

  // play triangle inside top screen
  const triCx = margin + topW / 2;
  const triCy = topY + topH / 2;
  const triR = topH * 0.28;
  for (let y = Math.floor(triCy - triR); y <= triCy + triR; y++) {
    for (let x = Math.floor(triCx - triR); x <= triCx + triR; x++) {
      // right-pointing triangle: x between left edge and hypotenuse
      const dx = (x - triCx) / triR;
      const dy = (y - triCy) / triR;
      if (dx >= -0.6 && dx <= 0.8 && Math.abs(dy) <= (0.8 - dx) * 0.9 && dx <= 0.8) {
        set(x, y, play);
      }
    }
  }

  // bottom screen (smaller, lower area)
  const botW = Math.round(size * 0.5);
  const botH = Math.round(size * 0.22);
  const botX = Math.round((size - botW) / 2);
  const botY = topY + topH + Math.round(size * 0.1);
  fillRect(botX, botY, botW, botH, bottomScreen);

  return px;
}

for (const size of [32, 128, 256]) {
  const png = encodePng(size, size, drawIcon(size));
  const name = size === 256 ? "256x256.png" : `${size}x${size}.png`;
  writeFileSync(join(outDir, name), png);
  console.log(`written src-tauri/icons/${name} (${png.length} bytes)`);
}
