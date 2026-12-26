// Generates placeholder CIA assets for the example project so it is
// build-ready out of the box: a 48x48 icon and a banner image.
// Usage: node scripts/generate-example-assets.mjs
import { deflateSync } from "node:zlib";
import { mkdirSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const __dirname = dirname(fileURLToPath(import.meta.url));
const outDir = join(__dirname, "../examples/minimal-project/assets");
mkdirSync(outDir, { recursive: true });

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
  ihdr[8] = 8;
  ihdr[9] = 6;
  const raw = Buffer.alloc(height * (1 + width * 4));
  for (let y = 0; y < height; y++) {
    raw[y * (1 + width * 4)] = 0;
    rgba.copy(raw, y * (1 + width * 4) + 1, y * width * 4, (y + 1) * width * 4);
  }
  return Buffer.concat([
    signature,
    chunk("IHDR", ihdr),
    chunk("IDAT", deflateSync(raw, { level: 9 })),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}
function hexToRgba(hex) {
  const n = parseInt(hex.slice(1), 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255, 255];
}
function solid(width, height, color) {
  const px = Buffer.alloc(width * height * 4);
  for (let i = 0; i < width * height; i++) color.copy(px, i * 4, 0, 4);
  return px;
}
function withRect(px, width, height, x0, y0, w, h, color) {
  for (let y = y0; y < y0 + h && y < height; y++)
    for (let x = x0; x < x0 + w && x < width; x++) color.copy(px, (y * width + x) * 4, 0, 4);
  return px;
}

// Icon: 48x48, dark blue background with a cyan square (player marker).
{
  const size = 48;
  let px = solid(size, size, Buffer.from(hexToRgba("#16213e")));
  px = withRect(px, size, size, 12, 12, 24, 24, Buffer.from(hexToRgba("#4cc9f0")));
  writeFileSync(join(outDir, "icon.png"), encodePng(size, size, px));
  console.log("written examples/minimal-project/assets/icon.png (48x48)");
}

// Banner: 400x120, dark background with a yellow accent bar.
{
  const w = 400;
  const h = 120;
  let px = solid(w, h, Buffer.from(hexToRgba("#0d1b2a")));
  px = withRect(px, w, h, 0, h - 16, w, 16, Buffer.from(hexToRgba("#ffd166")));
  writeFileSync(join(outDir, "banner.png"), encodePng(w, h, px));
  console.log("written examples/minimal-project/assets/banner.png (400x120)");
}
