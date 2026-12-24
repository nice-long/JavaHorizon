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
  #ui { position: fixed; right: 12px; bottom: 12px; display: flex; gap: 8px; }
  #ui button { width: 48px; height: 48px; font-size: 22px; border: none; border-radius: 8px; background: #ffffffcc; }
  #hint { position: fixed; left: 12px; top: 12px; color: #fff; opacity: .8; font-size: 14px; }
</style>
</head>
<body>
<canvas id="c"></canvas>
<div id="hint">Kéo để xoay</div>
<div id="ui">
  <button id="zin">+</button>
  <button id="zout">-</button>
  <button id="reset">⟲</button>
</div>
<script>
const blocks = __DATA__;
const solid = new Set(blocks.map(b => b.x + "," + b.y + "," + b.z));
const canvas = document.getElementById("c");
const ctx = canvas.getContext("2d");
const center = { x: 8, y: 2, z: 8 };
const DIST = 25;
let yaw = 0.6, pitch = -0.5, zoom = 1;

const SIDES = [
  { n: [0, 1, 0], shade: 1.0, quad: [[0,1,0],[1,1,0],[1,1,1],[0,1,1]] },
  { n: [0, -1, 0], shade: 0.5, quad: [[0,0,0],[1,0,0],[1,0,1],[0,0,1]] },
  { n: [1, 0, 0], shade: 0.8, quad: [[1,0,0],[1,1,0],[1,1,1],[1,0,1]] },
  { n: [-1, 0, 0], shade: 0.8, quad: [[0,0,0],[0,1,0],[0,1,1],[0,0,1]] },
  { n: [0, 0, 1], shade: 0.65, quad: [[0,0,1],[1,0,1],[1,1,1],[0,1,1]] },
  { n: [0, 0, -1], shade: 0.65, quad: [[0,0,0],[1,0,0],[1,1,0],[0,1,0]] }
];

function hexToRgb(h) {
  return [1, 3, 5].map(i => parseInt(h.substr(i, 2), 16));
}

// Chỉ vẽ các mặt tiếp xúc với không khí (face culling)
const faces = [];
for (const b of blocks) {
  const rgb = hexToRgb(b.c);
  for (const s of SIDES) {
    const nk = (b.x + s.n[0]) + "," + (b.y + s.n[1]) + "," + (b.z + s.n[2]);
    if (solid.has(nk)) continue;
    faces.push({
      pts: s.quad.map(q => [b.x + q[0], b.y + q[1], b.z + q[2]]),
      rgb: rgb.map(v => v * s.shade)
    });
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
    return { p, depth, rgb: fc.rgb };
  }).filter(it => it.p.every(v => v[2] > 1));

  items.sort((a, b) => b.depth - a.depth);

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

function resize() {
  canvas.width = innerWidth;
  canvas.height = innerHeight;
  draw();
}
window.addEventListener("resize", resize);

let dragging = false, lx = 0, ly = 0;
canvas.addEventListener("pointerdown", e => { dragging = true; lx = e.clientX; ly = e.clientY; });
canvas.addEventListener("pointermove", e => {
  if (!dragging) return;
  yaw += (e.clientX - lx) * 0.01;
  pitch += (e.clientY - ly) * 0.01;
  pitch = Math.max(-1.5, Math.min(1.5, pitch));
  lx = e.clientX; ly = e.clientY;
  draw();
});
const stop = () => { dragging = false; };
canvas.addEventListener("pointerup", stop);
canvas.addEventListener("pointercancel", stop);

document.getElementById("zin").onclick = () => { zoom = Math.min(4, zoom * 1.2); draw(); };
document.getElementById("zout").onclick = () => { zoom = Math.max(0.3, zoom / 1.2); draw(); };
document.getElementById("reset").onclick = () => { yaw = 0.6; pitch = -0.5; zoom = 1; draw(); };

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
                        let name = reg.get(id).map(|d| d.name.as_str()).unwrap_or("?");
                        items.push(format!(
                            "{{\"x\":{},\"y\":{},\"z\":{},\"c\":\"{}\"}}",
                            x, y, z, color(name)
                        ));
                    }
                }
            }
        }
    }
    let data = format!("[{}]", items.join(","));
    fs::write(path, TEMPLATE.replace("__DATA__", &data))
}

fn color(name: &str) -> &'static str {
    match name {
        "stone" => "#808080",
        "dirt" => "#8B5A2B",
        "grass" => "#4CAF50",
        "ruby" => "#E0115F",
        _ => "#CCCCCC",
    }
}
