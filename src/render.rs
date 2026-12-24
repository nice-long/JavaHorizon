use std::fs;

use crate::block::{BlockRegistry, AIR};
use crate::chunk::{Chunk, CHUNK_SIZE};

const TEMPLATE: &str = r##"<!DOCTYPE html>
<html lang="vi">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>JavaHorizon</title>
<style>
  html, body { margin: 0; height: 100%; overflow: hidden; background: #1e2a3a; font-family: sans-serif; }
  canvas { display: block; touch-action: none; }
  #ui { position: fixed; right: 8px; bottom: 8px; display: flex; flex-wrap: wrap; justify-content: flex-end; gap: 6px; max-width: 75vw; }
  #ui button { min-width: 48px; height: 44px; padding: 0 8px; font-size: 16px; border: none; border-radius: 8px; background: #ffffffdd; }
  #hint { position: fixed; left: 12px; top: 12px; color: #fff; opacity: .8; font-size: 14px; }
</style>
</head>
<body>
<canvas id="c"></canvas>
<div id="hint">Kéo để xoay · Chạm để đặt/phá</div>
<div id="ui">
  <button id="mode">Phá</button>
  <button id="blk">stone</button>
  <button id="zin">+</button>
  <button id="zout">-</button>
  <button id="reset">⟲</button>
</div>
<script>
const PALETTE = {
  stone: "#808080", dirt: "#8B5A2B", grass: "#4CAF50", ruby: "#E0115F",
  air: "#CCCCCC"
};
const NAMES = Object.keys(PALETTE).filter(n => n !== "air");
const initial = __DATA__;

const world = new Map();
function key(x, y, z) { return x + "," + y + "," + z; }
for (const b of initial) world.set(key(b.x, b.y, b.z), { x: b.x, y: b.y, z: b.z, n: b.n });

const canvas = document.getElementById("c");
const ctx = canvas.getContext("2d");
const center = { x: 8, y: 2, z: 8 };
const DIST = 25;
let yaw = 0.6, pitch = -0.5, zoom = 1;
let mode = "break";
let curIdx = 0;
let current = NAMES[0];

const SIDES = [
  { n: [0, 1, 0], shade: 1.0, quad: [[0,1,0],[1,1,0],[1,1,1],[0,1,1]] },
  { n: [0, -1, 0], shade: 0.5, quad: [[0,0,0],[1,0,0],[1,0,1],[0,0,1]] },
  { n: [1, 0, 0], shade: 0.8, quad: [[1,0,0],[1,1,0],[1,1,1],[1,0,1]] },
  { n: [-1, 0, 0], shade: 0.8, quad: [[0,0,0],[0,1,0],[0,1,1],[0,0,1]] },
  { n: [0, 0, 1], shade: 0.65, quad: [[0,0,1],[1,0,1],[1,1,1],[0,1,1]] },
  { n: [0, 0, -1], shade: 0.65, quad: [[0,0,0],[1,0,0],[1,1,0],[0,1,0]] }
];

function hexToRgb(h) {
  return [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16));
}

let faces = [];
let lastItems = [];

function rebuild() {
  faces = [];
  for (const b of world.values()) {
    const rgb = hexToRgb(PALETTE[b.n] || PALETTE.air);
    for (const s of SIDES) {
      const nk = key(b.x + s.n[0], b.y + s.n[1], b.z + s.n[2]);
      if (world.has(nk)) continue;
      faces.push({
        pts: s.quad.map(q => [b.x + q[0], b.y + q[1], b.z + q[2]]),
        rgb: rgb.map(v => v * s.shade),
        b: { x: b.x, y: b.y, z: b.z },
        n: s.n
      });
    }
  }
}

function project(p, W, H) {
  const x = p[0] - center.x, y = p[1] - center.y, z = p[2] - center.z;
  const cy = Math.cos(yaw), sy = Math.sin(yaw);
  const x1 = x * cy + z * sy, z1 = -x * sy + z * cy;
  const cp = Math.cos(pitch), sp = Math.sin(pitch);
  const y2 = y * cp - z1 * sp, z2 = y * sp + z1 * cp;
  const zz = z2 + DIST;
  const f = Math.min(W, H) * 1.2 * zoom / zz;
  return [W / 2 + x1 * f, H / 2 - y2 * f, zz];
}

function draw() {
  const W = canvas.width, H = canvas.height;
  ctx.fillStyle = "#1e2a3a";
  ctx.fillRect(0, 0, W, H);

  const items = faces.map(fc => {
    const p = fc.pts.map(q => project(q, W, H));
    const depth = p.reduce((a, v) => a + v[2], 0) / 4;
    return { p, depth, rgb: fc.rgb, b: fc.b, n: fc.n };
  }).filter(it => it.p.every(v => v[2] > 1));

  items.sort((a, b) => b.depth - a.depth);
  lastItems = items;

  for (const it of items) {
    ctx.beginPath();
    ctx.moveTo(it.p[0][0], it.p[0][1]);
    for (let i = 1; i < 4; i++) ctx.lineTo(it.p[i][0], it.p[i][1]);
    ctx.closePath();
    const [r, g, b] = it.rgb.map(Math.round);
    ctx.fillStyle = "rgb(" + r + "," + g + "," + b + ")";
    ctx.fill();
    ctx.strokeStyle = "rgba(0,0,0,0.25)";
    ctx.lineWidth = 0.5;
    ctx.stroke();
  }
}

function inQuad(px, py, p) {
  let sign = null;
  for (let i = 0; i < 4; i++) {
    const a = p[i], b = p[(i + 1) % 4];
    const cr = (b[0] - a[0]) * (py - a[1]) - (b[1] - a[1]) * (px - a[0]);
    if (Math.abs(cr) < 1e-9) continue;
    if (sign === null) sign = cr > 0;
    else if ((cr > 0) !== sign) return false;
  }
  return true;
}

function pick(px, py) {
  let best = null;
  for (const it of lastItems) {
    if (inQuad(px, py, it.p) && (!best || it.depth < best.depth)) best = it;
  }
  return best;
}

function act(e) {
  const hit = pick(e.clientX, e.clientY);
  if (!hit) return;
  if (mode === "break") {
    world.delete(key(hit.b.x, hit.b.y, hit.b.z));
  } else {
    const x = hit.b.x + hit.n[0], y = hit.b.y + hit.n[1], z = hit.b.z + hit.n[2];
    const k = key(x, y, z);
    if (!world.has(k)) world.set(k, { x, y, z, n: current });
  }
  rebuild();
  draw();
}

function resize() {
  canvas.width = innerWidth;
  canvas.height = innerHeight;
  draw();
}
window.addEventListener("resize", resize);

let dragging = false, lx = 0, ly = 0, down = null, moved = false;
canvas.addEventListener("pointerdown", e => {
  dragging = true; lx = e.clientX; ly = e.clientY;
  down = { x: e.clientX, y: e.clientY }; moved = false;
});
canvas.addEventListener("pointermove", e => {
  if (!dragging) return;
  if (down && Math.hypot(e.clientX - down.x, e.clientY - down.y) > 8) moved = true;
  yaw += (e.clientX - lx) * 0.01;
  pitch += (e.clientY - ly) * 0.01;
  pitch = Math.max(-1.5, Math.min(1.5, pitch));
  lx = e.clientX; ly = e.clientY;
  draw();
});
canvas.addEventListener("pointerup", e => {
  dragging = false;
  if (!moved) act(e);
});
canvas.addEventListener("pointercancel", () => { dragging = false; });

document.getElementById("mode").onclick = e => {
  mode = mode === "break" ? "place" : "break";
  e.target.textContent = mode === "break" ? "Phá" : "Đặt";
};
document.getElementById("blk").onclick = e => {
  curIdx = (curIdx + 1) % NAMES.length;
  current = NAMES[curIdx];
  e.target.textContent = current;
};
document.getElementById("zin").onclick = () => { zoom = Math.min(4, zoom * 1.2); draw(); };
document.getElementById("zout").onclick = () => { zoom = Math.max(0.3, zoom / 1.2); draw(); };
document.getElementById("reset").onclick = () => { yaw = 0.6; pitch = -0.5; zoom = 1; draw(); };

rebuild();
resize();
</script>
</body>
</html>
"##;

pub fn write_html(chunk: &Chunk, reg: &BlockRegistry, path: &str) -> std::io::Result<()> {
    let mut items = Vec::new();
    for y in 0..CHUNK_SIZE {
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                if let Some(id) = chunk.get(x, y, z) {
                    if id != AIR {
                        let name = reg.get(id).map(|d| d.name.as_str()).unwrap_or("stone");
                        items.push(format!(
                            "{{\"x\":{},\"y\":{},\"z\":{},\"n\":\"{}\"}}",
                            x, y, z, name
                        ));
                    }
                }
            }
        }
    }
    let data = format!("[{}]", items.join(","));
    fs::write(path, TEMPLATE.replace("__DATA__", &data))
}
