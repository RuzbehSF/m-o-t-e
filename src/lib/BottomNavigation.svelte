<script lang="ts">
  import { onMount } from 'svelte';
  import { House, MagnifyingGlass, MusicNote } from 'phosphor-svelte';
  import { horizontalChoices } from './ui-actions';

  export type Tab = 'Home' | 'Library' | 'Search';
  type NimbusFx = 'glow' | 'drop' | 'pop';

  interface Props {
    activeTab: Tab;
    onSelect: (tab: Tab) => void;
    tone?: 'light' | 'dark';
    motionReduced?: boolean;
  }

  let { activeTab, onSelect, tone = 'dark', motionReduced = false }: Props = $props();

  const navItems: readonly { name: Tab; icon: typeof House; fx: NimbusFx }[] = [
    { name: 'Home', icon: House, fx: 'glow' },
    { name: 'Library', icon: MusicNote, fx: 'drop' },
    { name: 'Search', icon: MagnifyingGlass, fx: 'pop' },
  ];

  const activeIndex = $derived(Math.max(0, navItems.findIndex((item) => item.name === activeTab)));

  const PAD = 10;

  const VERT = `attribute vec2 a;void main(){gl_Position=vec4(a,0.,1.);}`;
  const FRAG = `precision highp float;
uniform vec2 uRes;uniform float uDpr;uniform float uTime;uniform vec4 uPill;
uniform vec4 uBlob[6];uniform float uSy[6];uniform vec4 uRip[6];uniform vec3 uMouse;uniform float uDark;uniform float uAmb;
float sdRB(vec2 p,vec2 b,float r){vec2 q=abs(p)-b+r;return length(max(q,0.))+min(max(q.x,q.y),0.)-r;}
float sdCap(vec2 p,vec4 B,float sy){p-=B.xy;p.y/=sy;p.x=max(abs(p.x)-B.z,0.);return(length(p)-B.w)*min(1.,sy);}
float smin(float a,float b,float k){float h=clamp(.5+.5*(b-a)/k,0.,1.);return mix(b,a,h)-k*h*(1.-h);}
float dropD(vec2 p){float d=1e4;for(int i=0;i<6;i++){if(uBlob[i].w>.5){d=smin(d,sdCap(p,uBlob[i],uSy[i]),13.);}}return d;}
float pillD(vec2 p){vec2 h=uPill.zw*.5;return sdRB(p-uPill.xy-h,h,h.y);}
float lens(float d,float w){float t=clamp(-d/w,0.,1.);return sqrt(1.-(1.-t)*(1.-t));}
float waves(vec2 p){float w=0.;
 for(int i=0;i<6;i++){vec4 R=uRip[i];if(R.w>0.){float x=length(p-R.xy)-R.z*240.;w+=R.w*exp(-R.z*1.7)*sin(x*.3)*exp(-x*x/700.);}}
 vec2 m=p-uMouse.xy;w+=uMouse.z*3.6*exp(-dot(m,m)/1000.);
 w+=uAmb*(sin(p.x*.05+uTime*1.2)*.45+sin(p.x*.13-uTime*.85+p.y*.2)*.25);return w;}
float H(vec2 p){float dp=pillD(p);float wm=smoothstep(0.,7.,-dp);float wv=wm>0.?waves(p)*wm:0.;return lens(dp,uPill.w*.36)*2.4+lens(dropD(p),11.)*7.5+wv;}
float caus(vec2 p,float t){vec2 q=p;float c=0.;for(int i=0;i<3;i++){q+=vec2(sin(q.y*1.1+t),cos(q.x*1.3-t*.7))*.6;c+=1./(1.+16.*abs(sin(q.x)*sin(q.y)));}return c/3.;}
void main(){
 vec2 p=vec2(gl_FragCoord.x,uRes.y*uDpr-gl_FragCoord.y)/uDpr;
 float dp=pillD(p);
 if(dp>1.5){gl_FragColor=vec4(0.);return;}
 float dd=dropD(p);
 float h0=H(p);vec3 n=normalize(vec3(h0-H(p+vec2(1.,0.)),h0-H(p+vec2(0.,1.)),1.));
 vec3 V=vec3(0.,0.,1.);
 float spec=pow(max(dot(reflect(-normalize(vec3(-.45,-.8,.85)),n),V),0.),70.);
 float spec2=pow(max(dot(reflect(-normalize(vec3(.6,.75,.7)),n),V),0.),22.)*.3;
 float fres=clamp((1.-n.z)*4.,0.,1.);
 vec3 irid=.5+.5*cos(6.2831*(vec3(0.,.33,.67)+fres*.85+p.x*.0028+uTime*.035));
 float pm=smoothstep(1.,-1.,dp);float dm=smoothstep(1.,-1.,dd)*smoothstep(1.,-2.,dp);
 float sh=smoothstep(9.,-9.,dropD(p-vec2(0.,5.)))*(1.-dm)*pm*(.11+.07*uDark);
 vec3 c=vec3(.02,.04,.03)*sh;float a=sh;
 float pa=clamp(pm*(fres*.45+spec*.85+spec2),0.,1.);
 c=mix(vec3(1.),irid,.22*fres)*pa+c*(1.-pa);a=pa+a*(1.-pa);
 float th=lens(dd,11.);
 float cs=(th*dm>.001)?caus((p+n.xy*th*18.)*.085,uTime*.9):0.;
 vec3 tint=mix(vec3(.93,.95,.94),vec3(.84,.89,.86),uDark);
 float rim=dm*(1.-smoothstep(0.,8.,-dd));
 float cres=dm*smoothstep(.12,.55,dot(n.xy,normalize(vec2(.55,.85))))*smoothstep(0.,3.,-dd);
 float body=.5+.5*clamp(-n.y*3.,-1.,1.);
 float da=dm*(.26+.14*body)*(1.-.20*uDark);vec3 dc=mix(tint,vec3(1.),body*.65);
 float la=rim*.16;vec3 lc=mix(vec3(.306,.522,.420),vec3(.525,.780,.667),uDark);dc=lc*la+dc*da*(1.-la);da=la+da*(1.-la);
 la=clamp(cres*.7+smoothstep(.6,1.,cs)*.24*th*dm,0.,1.);dc=vec3(1.)*la+dc*(1.-la);da=la+da*(1.-la);
 la=clamp(dm*(spec*1.2+spec2*.5),0.,1.);dc=vec3(1.)*la+dc*(1.-la);da=la+da*(1.-la);
 la=dm*smoothstep(-2.,0.,dd)*.35;dc=mix(vec3(1.),lc,.28)*la+dc*(1.-la);da=la+da*(1.-la);
 c=dc+c*(1.-da);a=da+a*(1.-da);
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

  let trackEl = $state<HTMLDivElement>();
  let canvasEl = $state<HTMLCanvasElement>();
  let dropEl = $state<HTMLSpanElement>();
  const itemEls: (HTMLButtonElement | undefined)[] = [];

  let glState = $state<'on' | 'off'>('on');
  let fxState = $state<{ index: number; seq: number }>({ index: -1, seq: 0 });
  let fxTimer: ReturnType<typeof setTimeout> | null = null;
  let fxFrame = 0;
  let dropRippleTimer: ReturnType<typeof setTimeout> | null = null;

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

  let darkFactor = $derived(tone === 'dark' ? 1 : 0);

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
    for (const n of ['uRes', 'uDpr', 'uTime', 'uPill', 'uBlob', 'uSy', 'uRip', 'uMouse', 'uDark', 'uAmb']) {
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

      const satCount = Math.min(st.sats.length, 4);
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
      g.uniform1f(u.uDark, darkFactor);
      g.uniform1f(u.uAmb, st.reduce ? 0 : 1);
      g.clearColor(0, 0, 0, 0);
      g.clear(g.COLOR_BUFFER_BIT);
      g.drawArrays(g.TRIANGLES, 0, 3);
    } else if (dropEl) {
      const left = Math.min(st.a.x, st.b.x) - st.q - r - PAD;
      const width = sep + 2 * (st.q + r);
      dropEl.style.width = `${Math.max(0, width)}px`;
      dropEl.style.transform = `translateX(${left}px) scaleY(${st.sy.s})`;
    }
  }

  function step(dt: number, now: number) {
    const T = st.t;
    st.time += dt;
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
        const k = lead ? 210 : 72;
        const c = lead ? 25 : 13;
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
      if (!st.split && st.moving && sep - 2 * T.q - 2 * r > -6 && st.sats.length < 6) {
        st.split = true;
        const lo = bodies[1 - st.lead];
        const hi = bodies[st.lead];
        [0.3, 0.5, 0.72].forEach((t, j) => {
          st.sats.push({
            x: lo.x + (hi.x - lo.x) * t + (Math.random() - 0.5) * 6,
            y: T.cy + (Math.random() - 0.5) * 10,
            vx: (lo.v + hi.v) * 0.45,
            vy: (Math.random() - 0.5) * 60,
            r: 5 + Math.random() * 3 - j * 0.5,
            k: 70 + Math.random() * 90,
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
        if (Math.abs(T.x - d.x) < T.q + T.r * 0.5) d.r -= dt * 26;
        return d.r > 0.6;
      });
      if (st.sats.length) still = false;
    }

    if (st.moving && still) {
      st.moving = false;
      if (st.split || !st.reduce) {
        if (st.rips.length >= 6) st.rips.shift();
        st.rips.push({ x: T.x, y: T.cy, age: 0, amp: st.split ? 1.2 : 0.7 });
      }
    }

    st.rips.forEach((p) => (p.age += dt));
    st.rips = st.rips.filter((p) => p.age < 1.5);
    const target = st.mouse.on ? 1 : 0;
    st.mouse.s += (target - st.mouse.s) * Math.min(1, dt * 7);
  }

  function loop() {
    if (st.raf) return;
    st.last = performance.now();
    const tick = (now: number) => {
      const dt = Math.min((now - st.last) / 1000, 1 / 30);
      st.last = now;
      step(dt, now);
      draw();
      const busy =
        st.moving ||
        dragging ||
        st.rips.length > 0 ||
        st.sats.length > 0 ||
        st.mouse.s > 0.01 ||
        st.mouse.on;
      if (st.visible && busy) {
        st.raf = requestAnimationFrame(tick);
      } else {
        st.raf = 0;
      }
    };
    st.raf = requestAnimationFrame(tick);
  }

  function measure(snap = false) {
    const nav = trackEl;
    const el = itemEls[activeIndex];
    if (!nav || !el) return;
    const navRect = nav.getBoundingClientRect();
    const elRect = el.getBoundingClientRect();
    if (navRect.width <= 0 || navRect.height <= 0) return;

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
    } else if (Math.abs(nx - T.x) > 0.5) {
      st.lead = Math.abs(nx - st.a.x) >= Math.abs(nx - st.b.x) ? 0 : 1;
      st.lagFrom = performance.now() + 70;
      st.moving = true;
      st.split = false;
    }
    T.x = nx;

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
    if (!trackEl) return { x: PAD, y: PAD };
    const r = trackEl.getBoundingClientRect();
    return { x: clientX - r.left + PAD, y: clientY - r.top + PAD };
  }

  function addRipple(x: number, y: number, amp: number) {
    if (st.reduce) return;
    if (st.rips.length >= 6) st.rips.shift();
    st.rips.push({ x, y, age: 0, amp });
    loop();
  }

  function triggerFx(index: number) {
    if (fxFrame) cancelAnimationFrame(fxFrame);
    if (fxTimer) clearTimeout(fxTimer);
    const nextSeq = fxState.seq + 1;
    // Briefly clear data-fx for 1 animation frame so CSS @keyframes restart reliably on repeated/rapid taps
    fxState = { index: -1, seq: nextSeq };
    fxFrame = requestAnimationFrame(() => {
      fxFrame = 0;
      fxState = { index, seq: nextSeq };
    });
    fxTimer = setTimeout(() => {
      fxState = { index: -1, seq: nextSeq };
    }, 950);
  }

  function clampIndex(value: number): number {
    return Math.min(navItems.length - 1, Math.max(0, value));
  }

  function onPointerDown(event: PointerEvent) {
    if (event.button > 0 || !trackEl) return;
    const p = localPoint(event.clientX, event.clientY);
    addRipple(p.x, p.y, 0.8);

    pointerId = event.pointerId;
    startX = event.clientX;
    startY = event.clientY;
    startIndex = activeIndex;
    lastNotifiedIndex = activeIndex;
    startTime = performance.now();
    dragging = false;
    dragIndex = activeIndex;
  }

  function onPointerMove(event: PointerEvent) {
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

    const tabWidth = trackEl.getBoundingClientRect().width / navItems.length;
    if (tabWidth <= 0) return;

    const nextDragIndex = clampIndex(startIndex + dx / tabWidth);
    dragIndex = nextDragIndex;

    const hoveredIndex = Math.round(nextDragIndex);
    if (hoveredIndex !== lastNotifiedIndex) {
      lastNotifiedIndex = hoveredIndex;
      triggerFx(hoveredIndex);
      onSelect(navItems[hoveredIndex].name);
    }
  }

  function finishSwipe(event: PointerEvent, commit: boolean) {
    if (event.pointerId !== pointerId) return;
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
      if (navItems[targetIndex].name !== activeTab) {
        triggerFx(targetIndex);
        onSelect(navItems[targetIndex].name);
      }
    }
  }

  function handleTabClick(name: Tab, index: number) {
    if (performance.now() < suppressClickUntil) return;
    if (dropRippleTimer) {
      clearTimeout(dropRippleTimer);
      dropRippleTimer = null;
    }
    triggerFx(index);
    if (name === 'Library') {
      const el = itemEls[index];
      if (el && trackEl) {
        const nr = trackEl.getBoundingClientRect();
        const er = el.getBoundingClientRect();
        const rx = PAD + er.left - nr.left + er.width / 2;
        const ry = st.t.cy;
        dropRippleTimer = setTimeout(() => {
          dropRippleTimer = null;
          if (activeTab === 'Library') addRipple(rx, ry, 1.3);
        }, 260);
      }
    }
    onSelect(name);
  }

  onMount(() => {
    st.reduce = motionReduced || !!window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
    st.glc = canvasEl ? initGL(canvasEl) : null;
    if (!st.glc) glState = 'off';

    const onLost = (e: Event) => {
      e.preventDefault();
      st.glc = null;
      glState = 'off';
    };
    const onRestored = () => {
      if (!canvasEl) return;
      st.glc = initGL(canvasEl);
      glState = st.glc ? 'on' : 'off';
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
      const w = trackEl?.offsetWidth ?? 0;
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
      if (fxFrame) cancelAnimationFrame(fxFrame);
      if (fxTimer) clearTimeout(fxTimer);
      if (dropRippleTimer) clearTimeout(dropRippleTimer);
      releaseGL(true);
    };
  });

  $effect(() => {
    st.reduce = motionReduced || !!window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
  });

  $effect(() => {
    // Re-measure when activeTab changes
    void activeIndex;
    if (trackEl) measure(false);
  });

  $effect(() => {
    // Redraw immediately when theme tone switches
    void darkFactor;
    draw();
  });
</script>

<nav class="bottom-nav nimbus-nav" data-tone={tone} data-gl={glState} aria-label="Main navigation">
  <div
    class="nav-track"
    bind:this={trackEl}
    role="tablist"
    tabindex="-1"
    use:horizontalChoices
    onpointerdown={onPointerDown}
    onpointermove={onPointerMove}
    onpointerup={(e) => finishSwipe(e, true)}
    onpointercancel={(e) => finishSwipe(e, false)}
    onpointerleave={() => {
      if (st.mouse.on || st.mouse.s > 0.01) {
        st.mouse.on = false;
        loop();
      }
    }}
  >
    <span class="nimbus-glass" aria-hidden="true"></span>
    <canvas class="nimbus-water" bind:this={canvasEl} aria-hidden="true"></canvas>
    <span class="nimbus-drop" bind:this={dropEl} aria-hidden="true"></span>

    <div class="nav-tabs-grid">
      {#each navItems as item, i (item.name)}
        {@const isActive = activeTab === item.name}
        {@const playingFx = !motionReduced && fxState.index === i}
        <button
          bind:this={itemEls[i]}
          type="button"
          role="tab"
          class="nav-tab nimbus-item"
          class:active={isActive}
          aria-label={item.name}
          aria-selected={isActive}
          aria-current={isActive ? 'page' : undefined}
          tabindex={isActive ? 0 : -1}
          onclick={() => handleTabClick(item.name, i)}
        >
          <span class="tab-icon-wrap" aria-hidden="true">
            <span class="nv-ico" data-fx={playingFx ? item.fx : undefined}>
              <item.icon size={19} weight={isActive ? 'bold' : 'regular'} />
            </span>
          </span>
          <span class="tab-label" aria-hidden="true">{item.name.toLowerCase()}</span>
        </button>
      {/each}
    </div>
  </div>
</nav>

<style>
  .nimbus-nav {
    --n-tint: rgba(255, 255, 255, 0.14);
    --n-fg: #141816;
    --n-fg-soft: rgba(20, 24, 22, 0.62);
    --n-rim: rgba(255, 255, 255, 0.72);
    position: relative;
    isolation: isolate;
    user-select: none;
    -webkit-user-select: none;
    -webkit-tap-highlight-color: transparent;
  }
  .nimbus-nav[data-tone='dark'] {
    --n-tint: rgba(11, 13, 12, 0.28);
    --n-fg: #E5EBE7;
    --n-fg-soft: rgba(229, 235, 231, 0.64);
    --n-rim: rgba(229, 235, 231, 0.24);
  }

  .nav-track {
    position: relative;
    width: 100%;
    height: 100%;
    padding: 6px;
    box-sizing: border-box;
    touch-action: pan-y;
    isolation: isolate;
  }

  .nimbus-glass {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    z-index: -2;
    pointer-events: none;
    background: transparent;
  }

  .nimbus-water {
    position: absolute;
    left: -10px;
    top: -10px;
    z-index: -1;
    pointer-events: none;
  }
  .nimbus-nav[data-gl='off'] .nimbus-water {
    display: none;
  }

  .nimbus-drop {
    display: none;
    position: absolute;
    top: 6px;
    bottom: 6px;
    left: 0;
    border-radius: 999px;
    z-index: -1;
    pointer-events: none;
    will-change: transform, width;
    background:
      radial-gradient(120% 140% at 30% 0%, rgba(255, 255, 255, 0.78), rgba(255, 255, 255, 0) 55%),
      rgba(255, 255, 255, 0.42);
    box-shadow:
      inset 0 1px 1px rgba(255, 255, 255, 0.95),
      inset 0 -2px 5px rgba(78, 133, 107, 0.14),
      inset 0 0 0 1px rgba(78, 133, 107, 0.22),
      0 6px 16px -6px rgba(20, 24, 22, 0.24);
  }
  .nimbus-nav[data-tone='dark'] .nimbus-drop {
    background:
      radial-gradient(120% 140% at 30% 0%, rgba(255, 255, 255, 0.22), rgba(255, 255, 255, 0) 58%),
      rgba(229, 235, 231, 0.12);
    box-shadow:
      inset 0 1px 1px rgba(255, 255, 255, 0.36),
      inset 0 -2px 5px rgba(134, 199, 170, 0.16),
      inset 0 0 0 1px rgba(134, 199, 170, 0.24),
      0 6px 16px -6px rgba(0, 0, 0, 0.48);
  }
  .nimbus-nav[data-gl='off'] .nimbus-drop {
    display: block;
  }

  .nav-tabs-grid {
    position: relative;
    z-index: 1;
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    align-items: center;
    width: 100%;
    height: 100%;
  }

  .nav-tab {
    position: relative;
    z-index: 2;
    display: flex;
    flex-direction: row;
    align-items: center;
    justify-content: center;
    gap: 7px;
    width: 100%;
    height: 100%;
    margin: 0;
    padding: 0 10px;
    border: 0;
    border-radius: 999px;
    background: transparent;
    color: var(--n-fg-soft);
    cursor: pointer;
    outline: none;
    -webkit-tap-highlight-color: transparent;
    transition:
      color 0.25s ease,
      transform var(--mote-duration-tap) var(--mote-ease-decel);
  }
  .nav-tab:active {
    transform: scale(0.96);
  }
  .nav-tab.active,
  .nav-tab:hover {
    color: var(--n-fg);
  }
  :global(:root[data-theme='light']) .nav-tab.active {
    color: #141816;
  }
  :global(:root[data-theme='light']) .nav-tab:not(.active) {
    color: rgba(20, 24, 22, 0.62);
  }

  .nav-tab:focus-visible {
    outline: 2px solid var(--mote-accent, #74B093);
    outline-offset: -3px;
  }

  .tab-icon-wrap {
    position: relative;
    display: inline-grid;
    place-items: center;
    width: 20px;
    height: 20px;
    flex: none;
    transition: transform 0.42s cubic-bezier(0.3, 1.6, 0.5, 1);
  }
  .nv-ico {
    position: relative;
    display: inline-grid;
    place-items: center;
    width: 20px;
    height: 20px;
  }
  .nav-tab.active .tab-icon-wrap {
    transform: translateY(-1px) scale(1.06);
  }

  .tab-label {
    font-size: 12.5px;
    font-weight: 600;
    letter-spacing: 0.02em;
    line-height: 1;
    white-space: nowrap;
    pointer-events: none;
  }

  /* Nimbus per-icon micro-animations */
  .nv-ico[data-fx='pop'] {
    animation: nvPop 0.5s cubic-bezier(0.3, 1.6, 0.5, 1) both;
  }
  @keyframes nvPop {
    0% {
      transform: scale(0.72);
    }
    60% {
      transform: scale(1.2);
    }
    100% {
      transform: translateY(-1px) scale(1.06);
    }
  }

  .nv-ico[data-fx='glow'] {
    animation: nvHop 0.78s cubic-bezier(0.3, 1.4, 0.5, 1) both;
    transform-origin: 50% 100%;
  }
  @keyframes nvHop {
    0% {
      transform: none;
    }
    30% {
      transform: translateY(-5px) scale(1.04, 0.96);
    }
    55% {
      transform: translateY(0) scale(1.12, 0.88);
    }
    75% {
      transform: translateY(-2px) scale(0.98, 1.04);
    }
    100% {
      transform: translateY(-1px) scale(1.06);
    }
  }

  .nv-ico[data-fx='drop'] {
    animation: nvDrop 0.9s cubic-bezier(0.4, 0, 0.3, 1) both;
    transform-origin: 50% 100%;
  }
  @keyframes nvDrop {
    0% {
      transform: translateY(-1px);
    }
    26% {
      transform: translateY(-10px) scale(0.9, 1.12);
    }
    46% {
      transform: translateY(3px) scale(1.25, 0.72);
    }
    64% {
      transform: translateY(-2px) scale(0.94, 1.06);
    }
    82% {
      transform: translateY(0) scale(1.03, 0.98);
    }
    100% {
      transform: translateY(-1px) scale(1.06);
    }
  }
  .nv-ico[data-fx='drop']::before,
  .nv-ico[data-fx='drop']::after {
    content: '';
    position: absolute;
    bottom: 0;
    left: 50%;
    width: 4px;
    height: 4px;
    margin-left: -2px;
    border-radius: 50%;
    background: currentColor;
    opacity: 0;
    pointer-events: none;
  }
  .nv-ico[data-fx='drop']::before {
    animation: nvSplashL 0.9s ease-out both;
  }
  .nv-ico[data-fx='drop']::after {
    animation: nvSplashR 0.9s ease-out both;
  }
  @keyframes nvSplashL {
    0%,
    44% {
      opacity: 0;
      transform: none;
    }
    50% {
      opacity: 0.9;
      transform: translate(-5px, -6px);
    }
    75%,
    100% {
      opacity: 0;
      transform: translate(-11px, 1px) scale(0.4);
    }
  }
  @keyframes nvSplashR {
    0%,
    44% {
      opacity: 0;
      transform: none;
    }
    50% {
      opacity: 0.9;
      transform: translate(5px, -7px);
    }
    75%,
    100% {
      opacity: 0;
      transform: translate(12px, 1px) scale(0.4);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .nv-ico,
    .nv-ico::before,
    .nv-ico::after {
      animation: none !important;
      transition: none !important;
    }
  }
</style>
