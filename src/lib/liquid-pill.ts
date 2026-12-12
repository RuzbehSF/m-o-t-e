export const LIQUID_PILL_PAD = 10;

const VERT = `attribute vec2 a;void main(){gl_Position=vec4(a,0.,1.);}`;
const FRAG = `precision mediump float;
uniform vec2 uRes;uniform float uDpr;uniform float uTime;uniform vec4 uPill;
uniform vec4 uBlob[6];uniform float uSy[6];uniform vec4 uRip[6];uniform vec3 uMouse;uniform float uDark;uniform float uAmb;uniform float uHasRip;
float sdRB(vec2 p,vec2 b,float r){vec2 q=abs(p)-b+r;return length(max(q,0.))+min(max(q.x,q.y),0.)-r;}
float sdCap(vec2 p,vec4 B,float sy){p-=B.xy;p.y/=sy;p.x=max(abs(p.x)-B.z,0.);return(length(p)-B.w)*min(1.,sy);}
float smin(float a,float b,float k){float h=clamp(.5+.5*(b-a)/k,0.,1.);return mix(b,a,h)-k*h*(1.-h);}
float dropD(vec2 p){
 float d=smin(sdCap(p,uBlob[0],uSy[0]),sdCap(p,uBlob[1],uSy[1]),13.);
 for(int i=2;i<6;i++){if(uBlob[i].w<=.5)break;d=smin(d,sdCap(p,uBlob[i],uSy[i]),13.);}
 return d;
}
float shadowD(vec2 p){return smin(sdCap(p,uBlob[0],uSy[0]),sdCap(p,uBlob[1],uSy[1]),13.);}
float pillD(vec2 p){vec2 h=uPill.zw*.5;return sdRB(p-uPill.xy-h,h,h.y);}
float lens(float d,float w){float t=clamp(-d/w,0.,1.);return sqrt(1.-(1.-t)*(1.-t));}
float waves(vec2 p){
 float w=uAmb*(sin(p.x*.05+uTime*1.2)*.42+sin(p.x*.13-uTime*.85+p.y*.2)*.22);
 if(uHasRip>.5){
  for(int i=0;i<6;i++){vec4 R=uRip[i];if(R.w<=0.)break;float x=length(p-R.xy)-R.z*240.;float xs=x*.0377964;w+=R.w*exp(-R.z*2.8)*sin(x*.3)*exp(-xs*xs);}
 }
 if(uMouse.z>.01){vec2 m=(p-uMouse.xy)*.0316228;w+=uMouse.z*3.6*exp(-dot(m,m));}
 return w;
}
float caus(vec2 p,float t){vec2 q=p;float c=0.;for(int i=0;i<2;i++){q+=vec2(sin(q.y*1.1+t),cos(q.x*1.3-t*.7))*.6;c+=1./(1.+14.*abs(sin(q.x)*sin(q.y)));}return c*.5;}
void main(){
 vec2 p=vec2(gl_FragCoord.x,uRes.y*uDpr-gl_FragCoord.y)/uDpr;
 float dp=pillD(p);
 if(dp>1.5){gl_FragColor=vec4(0.);return;}
 float dd=dropD(p);
 float pw=uPill.w*.36;
 float h0=lens(dp,pw)*2.4;
 float hx=lens(pillD(p+vec2(1.,0.)),pw)*2.4;
 float hy=lens(pillD(p+vec2(0.,1.)),pw)*2.4;
 if(dd<3.){
  float wm=smoothstep(0.,7.,-dp);
  float w0=wm>0.?waves(p)*wm:0.;
  float wx=wm>0.?waves(p+vec2(1.,0.))*wm:0.;
  float wy=wm>0.?waves(p+vec2(0.,1.))*wm:0.;
  h0+=lens(dd,11.)*7.5+w0;
  hx+=lens(dropD(p+vec2(1.,0.)),11.)*7.5+wx;
  hy+=lens(dropD(p+vec2(0.,1.)),11.)*7.5+wy;
 }
 vec3 n=normalize(vec3(h0-hx,h0-hy,1.));
 vec3 V=vec3(0.,0.,1.);
 float spec=pow(max(dot(reflect(-normalize(vec3(-.45,-.8,.85)),n),V),0.),70.);
 float spec2=pow(max(dot(reflect(-normalize(vec3(.6,.75,.7)),n),V),0.),22.)*.3;
 float fres=clamp((1.-n.z)*4.,0.,1.);
 vec3 irid=.5+.5*cos(6.2831*(vec3(0.,.33,.67)+fres*.85+p.x*.0028+uTime*.035));
 float pm=smoothstep(1.,-1.,dp);
 float dm=smoothstep(1.,-1.,dd)*smoothstep(1.,-2.,dp);
 float sh=smoothstep(9.,-9.,shadowD(p-vec2(0.,5.)))*(1.-dm)*pm*(.14+.10*uDark);
 vec3 c=mix(vec3(.04,.09,.07),vec3(0.),uDark)*sh;
 float a=sh;
 float pa=clamp(pm*(fres*.42+spec*.85+spec2),0.,1.);
 c=mix(vec3(1.),irid,.22*fres)*pa+c*(1.-pa);
 a=pa+a*(1.-pa);
 if(dm>.001){
  float th=lens(dd,11.);
  float cs=th>.001?caus((p+n.xy*th*18.)*.085,uTime*.9):0.;
  float rim=dm*(1.-smoothstep(0.,8.,-dd));
  float cres=dm*smoothstep(.12,.55,dot(n.xy,normalize(vec2(.55,.85))))*smoothstep(0.,3.,-dd);
  float body=.5+.5*clamp(-n.y*3.,-1.,1.);
  vec3 lightCol=mix(vec3(.180,.345,.267),vec3(.345,.565,.459),body*.78);
  vec3 darkCol=mix(vec3(.845,.890,.865),vec3(.975,.988,.980),body*.78);
  vec3 dc=mix(lightCol,darkCol,uDark);
  float da=dm*(.85+.09*body);
  vec3 lc=mix(vec3(.525,.780,.667),vec3(.455,.690,.576),uDark);
  float la=rim*(.26-.06*uDark);
  dc=lc*la+dc*da*(1.-la);da=la+da*(1.-la);
  la=clamp(cres*(.55-.18*uDark)+smoothstep(.6,1.,cs)*(.22-.06*uDark)*th*dm,0.,1.);
  dc=vec3(1.)*la+dc*(1.-la);da=la+da*(1.-la);
  la=clamp(dm*(spec*(1.1-.25*uDark)+spec2*.45),0.,1.);
  dc=vec3(1.)*la+dc*(1.-la);da=la+da*(1.-la);
  la=dm*smoothstep(-2.,0.,dd)*.32;
  dc=mix(vec3(1.),lc,.32)*la+dc*(1.-la);da=la+da*(1.-la);
  c=dc+c*(1.-da);a=da+a*(1.-da);
 }
 gl_FragColor=vec4(c,a);
}`;

type Body = { x: number; v: number };
type Sat = { x: number; y: number; vx: number; vy: number; r: number; k: number };
type Rip = { x: number; y: number; age: number; amp: number };
type GLC = {
  gl: WebGLRenderingContext;
  program: WebGLProgram;
  buffer: WebGLBuffer | null;
  u: Record<string, WebGLUniformLocation | null>;
};

export interface LiquidPillOptions {
  getTrackEl: () => HTMLElement | undefined;
  getCanvasEl: () => HTMLCanvasElement | undefined;
  getDropEl: () => HTMLElement | undefined;
  getItemEl: (index: number) => HTMLElement | undefined;
  getItemCount: () => number;
  getActiveIndex: () => number;
  getDarkFactor: () => number;
  getReduceMotion: () => boolean;
  onGlChange: (gl: 'on' | 'off') => void;
  onSelectIndex: (index: number, fromDrag: boolean) => void;
}

export function createLiquidPillController(options: LiquidPillOptions) {
  const PAD = LIQUID_PILL_PAD;

  // Pre-allocated WebGL uniform buffers to eliminate per-frame GC allocations
  const blobsBuf = new Float32Array(24);
  const syBuf = new Float32Array(6);
  const ripsBuf = new Float32Array(24);
  let lastViewportW = -1;
  let lastViewportH = -1;

  // Swipe-to-switch state
  let dragging = false;
  let pointerId = -1;
  let startX = 0;
  let startY = 0;
  let startIndex = 0;
  let startTime = 0;
  let lastNotifiedIndex = -1;
  let suppressClickUntil = 0;
  let dragIndex = 0;

  // Waterline physics state
  const st = {
    a: { x: 0, v: 0 } as Body,
    b: { x: 0, v: 0 } as Body,
    sy: { s: 1, v: 0 },
    lead: 0 as 0 | 1,
    lagFrom: 0,
    sats: [] as Sat[],
    rips: [] as Rip[],
    t: { x: 0, cy: 0, q: 0, r: 21 },
    q: 0,
    mouse: { x: 0, y: 0, s: 0, on: false },
    moving: false,
    split: false,
    ready: false,
    w: 0,
    h: 0,
    visible: true,
    reduce: false,
    raf: 0,
    last: 0,
    time: 0,
    glc: null as GLC | null,
  };

  function initGL(canvas: HTMLCanvasElement): GLC | null {
    const gl = canvas.getContext('webgl', {
      premultipliedAlpha: true,
      alpha: true,
      antialias: false,
    }) as WebGLRenderingContext | null;
    if (!gl) return null;
    const sh = (type: number, src: string) => {
      const s = gl.createShader(type);
      if (!s) return null;
      gl.shaderSource(s, src);
      gl.compileShader(s);
      if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) {
        gl.deleteShader(s);
        return null;
      }
      return s;
    };
    const vs = sh(gl.VERTEX_SHADER, VERT);
    const fs = sh(gl.FRAGMENT_SHADER, FRAG);
    const p = gl.createProgram();
    if (!vs || !fs || !p) {
      if (vs) gl.deleteShader(vs);
      if (fs) gl.deleteShader(fs);
      if (p) gl.deleteProgram(p);
      return null;
    }
    gl.attachShader(p, vs);
    gl.attachShader(p, fs);
    gl.linkProgram(p);
    gl.deleteShader(vs);
    gl.deleteShader(fs);
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) {
      gl.deleteProgram(p);
      return null;
    }
    gl.useProgram(p);
    const buffer = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    const loc = gl.getAttribLocation(p, 'a');
    gl.enableVertexAttribArray(loc);
    gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);
    const u: Record<string, WebGLUniformLocation | null> = {};
    for (const n of ['uRes', 'uDpr', 'uTime', 'uPill', 'uBlob', 'uSy', 'uRip', 'uMouse', 'uDark', 'uAmb', 'uHasRip']) {
      u[n] = gl.getUniformLocation(p, n);
    }
    lastViewportW = -1;
    lastViewportH = -1;
    return { gl, program: p, buffer, u };
  }

  function releaseGL(loseCtx = false) {
    const glc = st.glc;
    st.glc = null;
    if (!glc) return;
    const { gl, program, buffer } = glc;
    try {
      if (!gl.isContextLost()) {
        if (buffer) gl.deleteBuffer(buffer);
        gl.deleteProgram(program);
        if (loseCtx) gl.getExtension('WEBGL_lose_context')?.loseContext();
      }
    } catch {}
  }

  function draw() {
    const T = st.t;
    const sep = Math.abs(st.a.x - st.b.x);
    const thin = Math.min(sep / (2 * (st.q + T.r) || 1), 1);
    const r = T.r * (1 - 0.3 * thin);

    if (st.glc && st.w > 0 && st.h > 0) {
      const { gl: g, u } = st.glc;
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      if (lastViewportW !== g.drawingBufferWidth || lastViewportH !== g.drawingBufferHeight) {
        lastViewportW = g.drawingBufferWidth;
        lastViewportH = g.drawingBufferHeight;
        g.viewport(0, 0, lastViewportW, lastViewportH);
      }
      g.uniform2f(u.uRes, st.w + PAD * 2, st.h + PAD * 2);
      g.uniform1f(u.uDpr, dpr);
      g.uniform1f(u.uTime, st.time);
      g.uniform4f(u.uPill, PAD, PAD, st.w, st.h);

      blobsBuf.fill(0);
      syBuf.fill(1);
      const head = st.lead === 0 ? st.a : st.b;
      const tail = st.lead === 0 ? st.b : st.a;
      blobsBuf[0] = head.x;
      blobsBuf[1] = T.cy;
      blobsBuf[2] = st.q * (1 - 0.25 * thin);
      blobsBuf[3] = T.r * (1 - 0.12 * thin);
      blobsBuf[4] = tail.x;
      blobsBuf[5] = T.cy;
      blobsBuf[6] = st.q * (1 - 0.8 * thin);
      blobsBuf[7] = T.r * (1 - 0.5 * thin);
      syBuf[0] = syBuf[1] = st.sy.s;

      const satCount = Math.min(st.sats.length, 3);
      for (let i = 0; i < satCount; i++) {
        const d = st.sats[i];
        const base = 8 + i * 4;
        blobsBuf[base] = d.x;
        blobsBuf[base + 1] = d.y;
        blobsBuf[base + 2] = 0;
        blobsBuf[base + 3] = d.r;
      }
      g.uniform4fv(u.uBlob, blobsBuf);
      g.uniform1fv(u.uSy, syBuf);

      ripsBuf.fill(0);
      const ripStart = Math.max(0, st.rips.length - 6);
      for (let i = ripStart; i < st.rips.length; i++) {
        const p = st.rips[i];
        const base = (i - ripStart) * 4;
        ripsBuf[base] = p.x;
        ripsBuf[base + 1] = p.y;
        ripsBuf[base + 2] = p.age;
        ripsBuf[base + 3] = p.amp;
      }
      g.uniform4fv(u.uRip, ripsBuf);
      g.uniform3f(u.uMouse, st.mouse.x, st.mouse.y, st.mouse.s);
      g.uniform1f(u.uDark, options.getDarkFactor());
      g.uniform1f(u.uAmb, st.reduce ? 0 : 1);
      g.uniform1f(u.uHasRip, st.rips.length > 0 ? 1 : 0);
      g.clearColor(0, 0, 0, 0);
      g.clear(g.COLOR_BUFFER_BIT);
      g.drawArrays(g.TRIANGLES, 0, 3);
    } else {
      const dropEl = options.getDropEl();
      if (dropEl) {
        const left = Math.min(st.a.x, st.b.x) - st.q - r - PAD;
        const width = sep + 2 * (st.q + r);
        dropEl.style.width = `${Math.max(0, width)}px`;
        dropEl.style.transform = `translateX(${left}px) scaleY(${st.sy.s})`;
      }
    }
  }

  function step(dt: number, now: number) {
    const T = st.t;
    st.time = (st.time + dt) % 62.8318;
    st.q += (T.q - st.q) * Math.min(1, dt * 12);
    const bodies = [st.a, st.b];
    let still = true;

    if (st.reduce) {
      st.a.x = st.b.x = T.x;
      st.a.v = st.b.v = 0;
      st.sy.s = 1;
      st.sy.v = 0;
      st.sats = [];
    } else {
      bodies.forEach((B, i) => {
        const lead = i === st.lead;
        const k = lead ? 230 : 82;
        const c = lead ? 26 : 14;
        const f = !lead && now < st.lagFrom ? 0.08 : 1;
        B.v += (k * (T.x - B.x) - c * B.v) * dt * f;
        B.x += B.v * dt;
        const lo = PAD + 6 + st.q + T.r - 3;
        const hi = PAD + st.w - 6 - st.q - T.r + 3;
        if (hi >= lo && (B.x < lo || B.x > hi)) {
          st.sy.v -= Math.min(Math.abs(B.v), 900) * 0.0016;
          B.x = Math.max(lo, Math.min(hi, B.x));
          B.v *= -0.25;
        }
        if (Math.abs(T.x - B.x) > 0.3 || Math.abs(B.v) > 3) still = false;
      });

      const L = bodies[st.lead];
      const syT = 1 - 0.2 * Math.min(Math.abs(L.v) / 1500, 1);
      st.sy.v += (280 * (syT - st.sy.s) - 9 * st.sy.v) * dt;
      st.sy.s += st.sy.v * dt;
      if (Math.abs(st.sy.s - 1) > 0.002 || Math.abs(st.sy.v) > 0.02) still = false;

      const sep = Math.abs(st.a.x - st.b.x);
      const r = T.r * (1 - 0.3 * Math.min(sep / (2 * (T.q + T.r) || 1), 1));
      if (!st.split && st.moving && sep - 2 * T.q - 2 * r > -6 && st.sats.length < 3) {
        st.split = true;
        const lo = bodies[1 - st.lead];
        const hi = bodies[st.lead];
        [0.32, 0.56, 0.76].forEach((t, j) => {
          st.sats.push({
            x: lo.x + (hi.x - lo.x) * t + (Math.random() - 0.5) * 6,
            y: T.cy + (Math.random() - 0.5) * 8,
            vx: (lo.v + hi.v) * 0.45,
            vy: (Math.random() - 0.5) * 52,
            r: 5 + Math.random() * 2.5 - j * 0.5,
            k: 80 + Math.random() * 90,
          });
        });
      }

      st.sats = st.sats.filter((d) => {
        d.vx += (d.k * (T.x - d.x) - 9 * d.vx) * dt;
        d.vy += (90 * (T.cy - d.y) - 7 * d.vy) * dt;
        d.x += d.vx * dt;
        d.y += d.vy * dt;
        d.x = Math.max(PAD + 8 + d.r, Math.min(PAD + st.w - 8 - d.r, d.x));
        d.y = Math.max(T.cy - T.r + d.r, Math.min(T.cy + T.r - d.r, d.y));
        if (Math.abs(T.x - d.x) < T.q + T.r * 0.5) d.r -= dt * 28;
        return d.r > 0.6;
      });
      if (st.sats.length) still = false;
    }

    if (st.moving && still) {
      st.moving = false;
      if (st.split || !st.reduce) {
        if (st.rips.length >= 4) st.rips.shift();
        st.rips.push({ x: T.x, y: T.cy, age: 0, amp: st.split ? 1.1 : 0.65 });
      }
    }

    st.rips.forEach((p) => (p.age += dt));
    st.rips = st.rips.filter((p) => p.age < 0.85);
    const target = st.mouse.on ? 1 : 0;
    st.mouse.s += (target - st.mouse.s) * Math.min(1, dt * 7);
  }

  function loop() {
    if (st.raf) return;
    const isBusy = () =>
      st.moving ||
      dragging ||
      st.rips.length > 0 ||
      st.sats.length > 0 ||
      st.mouse.s > 0.01 ||
      st.mouse.on;
    if (!st.visible || !isBusy()) return;
    st.last = performance.now();
    const tick = (now: number) => {
      const dt = Math.min((now - st.last) / 1000, 1 / 30);
      st.last = now;
      step(dt, now);
      draw();
      if (st.visible && isBusy()) {
        st.raf = requestAnimationFrame(tick);
      } else {
        st.raf = 0;
      }
    };
    st.raf = requestAnimationFrame(tick);
  }

  function measure(snap = false) {
    const trackEl = options.getTrackEl();
    const el = options.getItemEl(options.getActiveIndex());
    if (!trackEl || !el) return;
    const navRect = trackEl.getBoundingClientRect();
    const elRect = el.getBoundingClientRect();
    if (navRect.width <= 0 || navRect.height <= 0) return;

    const prevW = st.w;
    const prevX = st.t.x;
    st.w = navRect.width;
    st.h = navRect.height;

    const T = st.t;
    T.r = elRect.height / 2;
    T.q = Math.max(0, elRect.width / 2 - T.r);
    T.cy = PAD + (elRect.top - navRect.top) + elRect.height / 2;
    const nx = PAD + (elRect.left - navRect.left) + elRect.width / 2;

    if (!st.ready || snap) {
      st.a.x = st.b.x = nx;
      st.a.v = st.b.v = 0;
      st.q = T.q;
      st.ready = true;
    } else if (Math.abs(nx - prevX) > 0.5) {
      st.lead = Math.abs(nx - st.a.x) >= Math.abs(nx - st.b.x) ? 0 : 1;
      st.lagFrom = performance.now() + 70;
      st.moving = true;
      st.split = false;
    } else if (st.w === prevW) {
      return;
    }
    T.x = nx;

    const canvasEl = options.getCanvasEl();
    if (canvasEl) {
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      const W = st.w + PAD * 2;
      const Hh = st.h + PAD * 2;
      if (canvasEl.width !== Math.round(W * dpr) || canvasEl.height !== Math.round(Hh * dpr)) {
        canvasEl.width = Math.round(W * dpr);
        canvasEl.height = Math.round(Hh * dpr);
        canvasEl.style.width = `${W}px`;
        canvasEl.style.height = `${Hh}px`;
      }
    }

    draw();
    loop();
  }

  function localPoint(clientX: number, clientY: number) {
    const trackEl = options.getTrackEl();
    if (!trackEl) return { x: PAD, y: PAD };
    const r = trackEl.getBoundingClientRect();
    return { x: clientX - r.left + PAD, y: clientY - r.top + PAD };
  }

  function addRipple(x: number, y: number, amp: number) {
    if (st.reduce) return;
    if (st.rips.length >= 4) st.rips.shift();
    st.rips.push({ x, y, age: 0, amp });
    loop();
  }

  function clampIndex(value: number): number {
    return Math.min(Math.max(0, options.getItemCount() - 1), Math.max(0, value));
  }

  function onPointerDown(event: PointerEvent) {
    const trackEl = options.getTrackEl();
    if (event.button > 0 || !trackEl) return;
    const p = localPoint(event.clientX, event.clientY);
    addRipple(p.x, p.y, 0.75);

    const activeIdx = options.getActiveIndex();
    pointerId = event.pointerId;
    startX = event.clientX;
    startY = event.clientY;
    startIndex = activeIdx;
    lastNotifiedIndex = activeIdx;
    startTime = performance.now();
    dragging = false;
    dragIndex = activeIdx;
  }

  function onPointerMove(event: PointerEvent) {
    const trackEl = options.getTrackEl();
    if (event.pointerType === 'mouse' && trackEl) {
      const p = localPoint(event.clientX, event.clientY);
      st.mouse.x = p.x;
      st.mouse.y = p.y;
      st.mouse.on = true;
      loop();
    }

    if (event.pointerId !== pointerId || !trackEl) return;
    const dx = event.clientX - startX;
    const dy = event.clientY - startY;

    if (!dragging) {
      if (Math.abs(dx) < 8 || Math.abs(dx) <= Math.abs(dy)) return;
      dragging = true;
      try {
        trackEl.setPointerCapture(event.pointerId);
      } catch {}
    }

    const tabWidth = trackEl.getBoundingClientRect().width / Math.max(1, options.getItemCount());
    if (tabWidth <= 0) return;

    const nextDragIndex = clampIndex(startIndex + dx / tabWidth);
    dragIndex = nextDragIndex;

    const hoveredIndex = Math.round(nextDragIndex);
    if (hoveredIndex !== lastNotifiedIndex) {
      lastNotifiedIndex = hoveredIndex;
      options.onSelectIndex(hoveredIndex, true);
    }
  }

  function finishSwipe(event: PointerEvent, commit: boolean) {
    if (event.pointerId !== pointerId) return;
    const trackEl = options.getTrackEl();
    if (trackEl?.hasPointerCapture(event.pointerId)) {
      try {
        trackEl.releasePointerCapture(event.pointerId);
      } catch {}
    }

    const wasDragging = dragging;
    const dx = event.clientX - startX;
    const elapsed = Math.max(1, performance.now() - startTime);
    const velocity = Math.abs(dx) / elapsed;

    dragging = false;
    pointerId = -1;

    if (!wasDragging) return;
    suppressClickUntil = performance.now() + 260;

    if (commit) {
      let targetIndex = Math.round(dragIndex);
      if (targetIndex === startIndex && (Math.abs(dx) > 22 || velocity > 0.35)) {
        targetIndex = clampIndex(startIndex + (dx > 0 ? 1 : -1));
      }
      if (targetIndex !== options.getActiveIndex()) {
        options.onSelectIndex(targetIndex, true);
      }
    }
  }

  function onPointerLeave() {
    if (st.mouse.on || st.mouse.s > 0.01) {
      st.mouse.on = false;
      loop();
    }
  }

  function syncReduceMotion() {
    st.reduce = options.getReduceMotion() || !!window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
  }

  function shouldIgnoreClick(): boolean {
    return performance.now() < suppressClickUntil;
  }

  function mount(): () => void {
    syncReduceMotion();
    const canvasEl = options.getCanvasEl();
    const trackEl = options.getTrackEl();

    st.glc = canvasEl ? initGL(canvasEl) : null;
    if (!st.glc) options.onGlChange('off');

    const onLost = (e: Event) => {
      e.preventDefault();
      st.glc = null;
      options.onGlChange('off');
    };
    const onRestored = () => {
      const c = options.getCanvasEl();
      if (!c) return;
      st.glc = initGL(c);
      options.onGlChange(st.glc ? 'on' : 'off');
      measure(true);
    };
    canvasEl?.addEventListener('webglcontextlost', onLost);
    canvasEl?.addEventListener('webglcontextrestored', onRestored);

    const io = new IntersectionObserver(([e]) => {
      st.visible = e.isIntersecting;
      if (st.visible) loop();
    });
    if (trackEl) io.observe(trackEl);

    const onVis = () => {
      st.visible = document.visibilityState === 'visible';
      if (st.visible) loop();
    };
    document.addEventListener('visibilitychange', onVis);

    let lastW = -1;
    const ro = new ResizeObserver(() => {
      const w = options.getTrackEl()?.offsetWidth ?? 0;
      if (w !== lastW) {
        lastW = w;
        measure(true);
      }
    });
    if (trackEl) ro.observe(trackEl);

    measure(true);

    return () => {
      canvasEl?.removeEventListener('webglcontextlost', onLost);
      canvasEl?.removeEventListener('webglcontextrestored', onRestored);
      io.disconnect();
      ro.disconnect();
      document.removeEventListener('visibilitychange', onVis);
      cancelAnimationFrame(st.raf);
      st.raf = 0;
      releaseGL(true);
    };
  }

  return {
    get centerY() {
      return st.t.cy;
    },
    mount,
    measure,
    draw,
    addRipple,
    localPoint,
    syncReduceMotion,
    shouldIgnoreClick,
    onPointerDown,
    onPointerMove,
    finishSwipe,
    onPointerLeave,
  };
}
