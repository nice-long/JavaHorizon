//! Server nhỏ chạy trên máy: Rust tính game, trình duyệt chỉ vẽ và gửi nút bấm.
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::block::AIR;
use crate::game::Game;
use crate::player::Input;

const PAGE: &str = r##"<!DOCTYPE html>
<html lang="vi"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, user-scalable=no">
<title>JavaHorizon</title>
<style>
 html,body{margin:0;height:100%;overflow:hidden;background:#87b5e8;font-family:sans-serif;user-select:none;-webkit-user-select:none}
 canvas{display:block;touch-action:none}
 button{width:56px;height:52px;border:0;border-radius:10px;background:#ffffffcc;font-size:18px;touch-action:none}
 #pad{position:fixed;left:10px;bottom:10px;display:grid;grid-template-columns:repeat(3,56px);gap:4px}
 #act{position:fixed;right:10px;bottom:10px;display:flex;flex-direction:column;gap:6px}
 #act button{width:84px}
 #hud{position:fixed;left:10px;top:10px;color:#000;font-size:14px}
</style></head><body>
<canvas id="c"></canvas><div id="hud"></div>
<div id="pad"><i></i><button data-k="f">▲</button><i></i>
<button data-k="l">◀</button><button data-k="b">▼</button><button data-k="r">▶</button></div>
<div id="act"><button id="mode">Phá</button><button id="blk">grass</button><button data-k="j">Nhảy</button></div>
<script>
const COL={stone:[128,128,128],dirt:[139,90,43],grass:[76,175,80]};
const NAMES=Object.keys(COL), DIST=18;
const SIDES=[[[0,1,0],1,[[0,1,0],[1,1,0],[1,1,1],[0,1,1]]],[[0,-1,0],.5,[[0,0,0],[1,0,0],[1,0,1],[0,0,1]]],
[[1,0,0],.8,[[1,0,0],[1,1,0],[1,1,1],[1,0,1]]],[[-1,0,0],.8,[[0,0,0],[0,1,0],[0,1,1],[0,0,1]]],
[[0,0,1],.65,[[0,0,1],[1,0,1],[1,1,1],[0,1,1]]],[[0,0,-1],.65,[[0,0,0],[1,0,0],[1,1,0],[0,1,0]]]];
const c=document.getElementById("c"),g=c.getContext("2d"),$=id=>document.getElementById(id);
let yaw=.6,pitch=-.7,mode="pha",cur=2,pos=[0,9,0],inv={},blocks=new Map(),drawn=[],loaded=null,keys={},target=[0,9,0];
const k=(x,y,z)=>x+","+y+","+z;
async function loadWorld(){
 loaded=target.slice();
 const t=await (await fetch("/world")).text(), m=new Map();
 for(const l of t.split("\n")){if(!l)continue;const [x,y,z,n]=l.split(" ");m.set(k(+x,+y,+z),[+x,+y,+z,n])}
 blocks=m;
}
function draw(){
 if(c.width!=innerWidth||c.height!=innerHeight){c.width=innerWidth;c.height=innerHeight}
 const W=c.width,H=c.height,cy=Math.cos(yaw),sy=Math.sin(yaw),cp=Math.cos(pitch),sp=Math.sin(pitch);
 const mid=[pos[0],pos[1]+1.6,pos[2]];
 const cam=[mid[0]+DIST*cp*sy,mid[1]-DIST*sp,mid[2]-DIST*cp*cy];
 const pr=p=>{const x=p[0]-mid[0],y=p[1]-mid[1],z=p[2]-mid[2],x1=x*cy+z*sy,z1=-x*sy+z*cy,
  y2=y*cp-z1*sp,zz=y*sp+z1*cp+DIST,f=Math.max(W,H)/zz;return[W/2+x1*f,H/2-y2*f,zz]};
 drawn=[];
 const add=(b,n,q,col)=>{
  const mx=q.reduce((a,v)=>[a[0]+v[0]/4,a[1]+v[1]/4,a[2]+v[2]/4],[0,0,0]);
  if(n.reduce((a,v,i)=>a+v*(cam[i]-mx[i]),0)<=0)return;
  const p=q.map(pr);if(p.some(v=>v[2]<1))return;
  drawn.push({p,d:Math.hypot(mx[0]-cam[0],mx[1]-cam[1],mx[2]-cam[2]),col,b,n})};
 for(const [x,y,z,name] of blocks.values())for(const [n,s,q] of SIDES){
  if(blocks.has(k(x+n[0],y+n[1],z+n[2])))continue;
  add([x,y,z],n,q.map(v=>[x+v[0],y+v[1],z+v[2]]),(COL[name]||[200,0,200]).map(v=>v*s*((x+z)&1?1:.9)|0))}
 for(const [n,s,q] of SIDES)add(null,n,q.map(v=>[pos[0]+(v[0]-.5)*.6,pos[1]+v[1]*1.8,pos[2]+(v[2]-.5)*.6]),[220*s|0,60*s|0,60*s|0]);
 drawn.sort((a,b)=>b.d-a.d);
 g.clearRect(0,0,W,H);
 for(const f of drawn){g.beginPath();f.p.forEach((v,i)=>i?g.lineTo(v[0],v[1]):g.moveTo(v[0],v[1]));g.closePath();
  g.fillStyle="rgb("+f.col+")";g.fill()}
 $("hud").textContent=NAMES[cur]+": "+(inv[NAMES[cur]]||0)+" | "+pos.map(v=>v.toFixed(1)).join(", ");
}
async function loop(){
 try{
  const f=(keys.f?1:0)-(keys.b?1:0), r=(keys.r?1:0)-(keys.l?1:0);
  const dx=-Math.sin(yaw)*f+Math.cos(yaw)*r, dz=Math.cos(yaw)*f+Math.sin(yaw)*r;
  const t=(await (await fetch(`/tick?dx=${dx}&dz=${dz}&j=${keys.j?1:0}`)).text()).trim().split("\n");
  target=t[0].split(" ").map(Number);inv={};
  for(const l of t.slice(1)){const [n,q]=l.split(" ");inv[n]=+q}
  if(!loaded||Math.hypot(target[0]-loaded[0],target[1]-loaded[1],target[2]-loaded[2])>2)await loadWorld();
  
 }catch(e){$("hud").textContent="Mất kết nối với game"}
 setTimeout(loop,30);
}
for(const b of document.querySelectorAll("[data-k]")){
 b.onpointerdown=e=>{b.setPointerCapture(e.pointerId);keys[b.dataset.k]=true};
 b.onpointerup=b.onpointercancel=()=>keys[b.dataset.k]=false;
 b.oncontextmenu=e=>e.preventDefault();
}
$("mode").onclick=e=>{mode=mode=="pha"?"dat":"pha";e.target.textContent=mode=="pha"?"Phá":"Đặt"};
$("blk").onclick=e=>{cur=(cur+1)%NAMES.length;e.target.textContent=NAMES[cur]};
let down=null,last=null;
c.onpointerdown=e=>{down=last=[e.clientX,e.clientY,false]};
c.onpointermove=e=>{if(!last)return;
 if(Math.hypot(e.clientX-down[0],e.clientY-down[1])>8)down[2]=true;
 yaw+=(e.clientX-last[0])*.01;pitch=Math.max(-1.5,Math.min(-.1,pitch-(e.clientY-last[1])*.01));
 last=[e.clientX,e.clientY]};
c.onpointercancel=()=>last=null;
c.onpointerup=async e=>{last=null;if(down[2])return;
 for(let i=drawn.length-1;i>=0;i--){const f=drawn[i];let pos_=0,neg=0;
  for(let j=0;j<4;j++){const a=f.p[j],b=f.p[(j+1)%4],v=(b[0]-a[0])*(e.clientY-a[1])-(b[1]-a[1])*(e.clientX-a[0]);v>0?pos_++:neg++}
  if(pos_&&neg)continue;if(!f.b)return;
  const t=mode=="pha"?f.b:f.b.map((v,a)=>v+f.n[a]);
  await fetch(`/${mode}?x=${t[0]}&y=${t[1]}&z=${t[2]}&n=${NAMES[cur]}`);await loadWorld();return}
};
let seen="",old=null;
function frame(){pos=pos.map((v,i)=>v+(target[i]-v)*.35);const s=[pos.map(v=>v.toFixed(2)),yaw,pitch,cur,innerWidth,innerHeight].join();if(s!=seen||blocks!==old){seen=s;old=blocks;draw()}requestAnimationFrame(frame)}
loop();frame();
</script></body></html>
"##;

struct State {
    game: Game,
    last: Instant,
}

fn param<'a>(query: &'a str, key: &str) -> Option<&'a str> {
    query.split('&').filter_map(|p| p.split_once('=')).find(|(k, _)| *k == key).map(|(_, v)| v)
}

fn num(query: &str, key: &str) -> f64 {
    param(query, key).and_then(|v| v.parse().ok()).filter(|v: &f64| v.is_finite()).unwrap_or(0.0)
}

impl State {
    /// Chạy đủ số tick theo thời gian thật (20 tick mỗi giây).
    fn tick(&mut self, query: &str) -> String {
        let input = Input {
            dx: num(query, "dx"),
            dz: num(query, "dz"),
            jump: num(query, "j") == 1.0,
        };
        let step = Duration::from_millis(50);
        // Bị gián đoạn lâu (tắt màn hình) thì bỏ qua phần trễ
        if self.last.elapsed() > step * 10 {
            self.last = Instant::now() - step;
        }
        while self.last.elapsed() >= step {
            self.game.step(input);
            self.last += step;
        }
        let [x, y, z] = self.game.player.pos;
        let mut out = format!("{x} {y} {z}\n");
        for name in ["stone", "dirt", "grass"] {
            if let Some(id) = self.game.reg.id_of(name) {
                out += &format!("{name} {}\n", self.game.inv.count(id));
            }
        }
        out
    }

    /// Các block quanh người chơi có ít nhất một mặt hở.
    fn world(&self) -> String {
        const R: i32 = 8;
        let [px, py, pz] = self.game.player.pos.map(|v| v.floor() as i32);
        let level = &self.game.level;
        let mut out = String::new();
        for x in px - R..=px + R {
            for y in py - 6..=py + 6 {
                for z in pz - R..=pz + R {
                    let id = level.get(x, y, z);
                    let open = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)]
                        .iter()
                        .any(|&(a, b, c)| level.get(x + a, y + b, z + c) == AIR);
                    if id != AIR && open {
                        if let Some(d) = self.game.reg.get(id) {
                            out += &format!("{x} {y} {z} {}\n", d.name);
                        }
                    }
                }
            }
        }
        out
    }

    fn edit(&mut self, path: &str, query: &str) {
        let cell = ["x", "y", "z"].map(|k| num(query, k) as i32);
        // Chỉ cho chạm tới block gần người chơi
        let p = self.game.player.pos;
        let far = (0..3).any(|a| (cell[a] as f64 - p[a]).abs() > 6.0);
        if far {
            return;
        }
        if path == "/pha" {
            self.game.break_block(cell);
        } else if let Some(id) = param(query, "n").and_then(|n| self.game.reg.id_of(n)) {
            self.game.place_block(cell, id);
        }
    }
}

fn handle(mut stream: TcpStream, state: &Mutex<State>) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut reader = BufReader::new((&stream).take(8192));
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let mut header = String::new();
    while reader.read_line(&mut header)? > 2 {
        header.clear();
    }
    let url = line.split_whitespace().nth(1).unwrap_or("/");
    let (path, query) = url.split_once('?').unwrap_or((url, ""));
    let (kind, body) = {
        let Ok(mut s) = state.lock() else { return Ok(()) };
        match path {
            "/" => ("text/html", PAGE.to_string()),
            "/tick" => ("text/plain", s.tick(query)),
            "/world" => ("text/plain", s.world()),
            "/pha" | "/dat" => {
                s.edit(path, query);
                ("text/plain", String::new())
            }
            _ => ("text/plain", String::new()),
        }
    };
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: {kind}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

pub fn run(game: Game, addr: &str) -> std::io::Result<()> {
    let listener = TcpListener::bind(addr)?;
    println!("Mở trình duyệt: http://{addr}  (Ctrl+C để thoát)");
    let state = Arc::new(Mutex::new(State { game, last: Instant::now() }));
    for stream in listener.incoming().flatten() {
        let state = state.clone();
        std::thread::spawn(move || handle(stream, &state));
    }
    Ok(())
}
