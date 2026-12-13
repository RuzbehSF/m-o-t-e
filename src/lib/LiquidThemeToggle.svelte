<script lang="ts">
  import { onMount, untrack } from 'svelte';

  export interface ToggleAccentColors {
    toggleTopL: readonly [number, number, number];
    toggleBotL: readonly [number, number, number];
    toggleTopD: readonly [number, number, number];
    toggleBotD: readonly [number, number, number];
    pillRimL: readonly [number, number, number];
  }

  const DEFAULT_TOGGLE_ACCENT: ToggleAccentColors = {
    toggleTopL: [0.455, 0.690, 0.576],
    toggleBotL: [0.204, 0.380, 0.294],
    toggleTopD: [0.306, 0.522, 0.420],
    toggleBotD: [0.157, 0.278, 0.220],
    pillRimL: [0.525, 0.780, 0.667],
  };

  let {
    checked = false,
    onCheckedChange,
    tone = 'light',
    accent,
    size = 34,
    disabled = false,
    motionReduced = false,
    label = 'Dark mode',
    className = '',
  }: {
    checked?: boolean;
    onCheckedChange?: (checked: boolean) => void;
    tone?: 'light' | 'dark';
    accent?: ToggleAccentColors;
    size?: number;
    disabled?: boolean;
    motionReduced?: boolean;
    label?: string;
    className?: string;
  } = $props();

  const VERT = `attribute vec2 a;void main(){gl_Position=vec4(a,0.,1.);}`;
  const FRAG = `precision mediump float;
uniform vec2 uRes;uniform float uDpr;uniform float uS;uniform float uTime;uniform vec4 uPill;uniform vec4 uFill;
uniform vec4 uBlob[6];uniform float uSy;uniform vec4 uRip[4];uniform vec3 uMouse;uniform float uDark;uniform float uAmb;uniform float uHasRip;uniform float uHasSat;uniform vec4 uDropBox;
uniform vec3 uFillTopL;uniform vec3 uFillBotL;uniform vec3 uFillTopD;uniform vec3 uFillBotD;uniform vec3 uRimL;
float sdRB(vec2 p,vec2 b,float r){vec2 q=abs(p)-b+r;return length(max(q,0.))+min(max(q.x,q.y),0.)-r;}
float sdCap(vec2 p,vec4 B,float sy){p-=B.xy;p.y/=sy;p.x=max(abs(p.x)-B.z,0.);return(length(p)-B.w)*min(1.,sy);}
float smin(float a,float b,float k){float h=clamp(.5+.5*(b-a)/k,0.,1.);return mix(b,a,h)-k*h*(1.-h);}
float dropD(vec2 p){
 float d=smin(sdCap(p,uBlob[0],uSy),sdCap(p,uBlob[1],uSy),10.);
 if(uHasSat>.5){
  for(int i=2;i<6;i++){
   vec4 B=uBlob[i];
   if(B.w<=.5)break;
   d=smin(d,length(p-B.xy)-B.w,10.);
  }
 }
 return d;
}
float pillD(vec2 p){vec2 h=uPill.zw*.5;return sdRB(p-uPill.xy-h,h,h.y);}
float fillRaw(vec2 p,float dd){float w=(sin(p.y*.3+uTime*5.)+.6*sin(p.y*.17-uTime*3.3))*uFill.y;return smin(p.x-uFill.x-w,dd+3.+(1.-uFill.z)*60.,9.);}
float lens(float d,float w){float t=clamp(-d/w,0.,1.);return sqrt(1.-(1.-t)*(1.-t));}
float waves(vec2 p){
 float w=uAmb*(sin(p.x*.05+uTime*1.2)*.45+sin(p.x*.13-uTime*.85+p.y*.2)*.25);
 if(uHasRip>.5){
  for(int i=0;i<4;i++){vec4 R=uRip[i];if(R.w<=0.)break;float x=length(p-R.xy)-R.z*240.;float xs=x*.0377964;w+=R.w*exp(-R.z*1.7)*sin(x*.3)*exp(-xs*xs);}
 }
 if(uMouse.z>.01){vec2 m=(p-uMouse.xy)*.0316228;w+=uMouse.z*3.6*exp(-dot(m,m));}
 return w;
}
float Hval(vec2 p,float dp,float dd,float fd){
 float wm=smoothstep(0.,7.,-dp);
 float wv=wm>0.?waves(p)*wm:0.;
 return lens(dp,uPill.w*.36)*2.4+lens(fd,9.)*2.2+lens(dd,11.)*7.5+wv;
}
float caus(vec2 p,float t){vec2 q=p;float c=0.;for(int i=0;i<3;i++){q+=vec2(sin(q.y*1.1+t),cos(q.x*1.3-t*.7))*.6;c+=1./(1.+16.*abs(sin(q.x)*sin(q.y)));}return c/3.;}
void main(){
 vec2 p=vec2(gl_FragCoord.x,uRes.y*uDpr-gl_FragCoord.y)/uDpr/uS;
 float dp=pillD(p);
 if(dp>1.5){gl_FragColor=vec4(0.);return;}
 bool inBox=p.x>=uDropBox.x&&p.x<=uDropBox.z&&p.y>=uDropBox.y&&p.y<=uDropBox.w;
 float dd=inBox?dropD(p):100.;
 float fd=max(dp+2.,fillRaw(p,dd));
 vec2 px=p+vec2(1.,0.);
 vec2 py=p+vec2(0.,1.);
 float dpx=pillD(px);float dpy=pillD(py);
 float ddx=inBox?dropD(px):100.;float ddy=inBox?dropD(py):100.;
 float fdx=max(dpx+2.,fillRaw(px,ddx));float fdy=max(dpy+2.,fillRaw(py,ddy));
 float h0=Hval(p,dp,dd,fd);
 vec3 n=normalize(vec3(h0-Hval(px,dpx,ddx,fdx),h0-Hval(py,dpy,ddy,fdy),1.));
 vec3 V=vec3(0.,0.,1.);
 float spec=pow(max(dot(reflect(-normalize(vec3(-.45,-.8,.85)),n),V),0.),70.);
 float spec2=pow(max(dot(reflect(-normalize(vec3(.6,.75,.7)),n),V),0.),22.)*.3;
 float fres=clamp((1.-n.z)*4.,0.,1.);
 vec3 irid=.5+.5*cos(6.2831*(vec3(0.,.33,.67)+fres*.85+p.x*.0028+uTime*.035));
 float pm=smoothstep(1.,-1.,dp);float dm=dd<1.5?smoothstep(1.,-1.,dd)*smoothstep(1.,-2.,dp):0.;
 float fm=smoothstep(1.,-1.,fd)*pm;
 float depth=clamp((p.y-uPill.y)/uPill.w,0.,1.);
 vec3 wc=mix(mix(uFillTopL,uFillBotL,depth),mix(uFillTopD,uFillBotD,depth),uDark);
 float cw=(fm>.001)?caus((p+n.xy*8.)*.09,uTime*.8):0.;
 wc+=mix(vec3(1.),uRimL,.45)*smoothstep(.55,1.,cw)*.28;
 wc=mix(wc,vec3(.95,.97,.96),fm*(1.-smoothstep(0.,2.5,-fd))*.62);
 float wa=fm*(.80+.08*uDark);
 vec3 c=wc*wa;float a=wa;
 float sh=inBox?smoothstep(9.,-9.,dropD(p-vec2(0.,5.)))*(1.-dm)*pm*(.18+.1*uDark):0.;
 c=vec3(.02,.04,.03)*sh+c*(1.-sh);a=sh+a*(1.-sh);
 float pa=clamp(pm*(fres*.45+spec*.85+spec2),0.,1.);
 c=mix(vec3(1.),irid,.22*fres)*pa+c*(1.-pa);a=pa+a*(1.-pa);
 if(dm>.001){
  float th=lens(dd,11.);
  float cs=th>.001?caus((p+n.xy*th*18.)*.085,uTime*.9):0.;
  vec3 tint=mix(vec3(.94,.96,.95),vec3(.85,.90,.88),uDark);
  float rim=dm*(1.-smoothstep(0.,8.,-dd));
  float cres=dm*smoothstep(.12,.55,dot(n.xy,normalize(vec2(.55,.85))))*smoothstep(0.,3.,-dd);
  float body=.5+.5*clamp(-n.y*3.,-1.,1.);
  float da=dm*(mix(.62,.76,uDark)+.18*body);vec3 dc=mix(tint,vec3(1.),body*.65);
  float la=rim*.20;vec3 lc=mix(uFillTopD,uRimL,uDark);dc=lc*la+dc*da*(1.-la);da=la+da*(1.-la);
  la=clamp(cres*.7+smoothstep(.6,1.,cs)*.24*th*dm,0.,1.);dc=vec3(1.)*la+dc*(1.-la);da=la+da*(1.-la);
  la=clamp(dm*(spec*1.2+spec2*.5),0.,1.);dc=vec3(1.)*la+dc*(1.-la);da=la+da*(1.-la);
  la=dm*smoothstep(-2.,0.,dd)*.35;dc=mix(vec3(1.),lc,.28)*la+dc*(1.-la);da=la+da*(1.-la);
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

  function geometry(targetSize: number) {
    const h = Math.max(20, Math.round(targetSize));
    const w = Math.round(h * 1.85);
    const pad = h * 0.1;
    const r = h / 2 - pad;
    const PAD = Math.round(h * 0.45);
    return { w, h, pad, r, PAD, xOff: PAD + pad + r, xOn: PAD + w - pad - r, cy: PAD + h / 2, S: r / 21 };
  }

  function initGL(canvas: HTMLCanvasElement): GLC | null {
    const glCtx = canvas.getContext('webgl', {
      premultipliedAlpha: true,
      alpha: true,
      antialias: false,
      depth: false,
      stencil: false,
      preserveDrawingBuffer: false,
      powerPreference: 'high-performance',
    });
    if (!glCtx) return null;
    const sh = (type: number, src: string) => {
      const s = glCtx.createShader(type);
      if (!s) return null;
      glCtx.shaderSource(s, src);
      glCtx.compileShader(s);
      if (!glCtx.getShaderParameter(s, glCtx.COMPILE_STATUS)) {
        glCtx.deleteShader(s);
        return null;
      }
      return s;
    };
    const vs = sh(glCtx.VERTEX_SHADER, VERT);
    const fs = sh(glCtx.FRAGMENT_SHADER, FRAG);
    const p = glCtx.createProgram();
    if (!vs || !fs || !p) {
      if (vs) glCtx.deleteShader(vs);
      if (fs) glCtx.deleteShader(fs);
      if (p) glCtx.deleteProgram(p);
      return null;
    }
    glCtx.attachShader(p, vs);
    glCtx.attachShader(p, fs);
    glCtx.linkProgram(p);
    glCtx.deleteShader(vs);
    glCtx.deleteShader(fs);
    if (!glCtx.getProgramParameter(p, glCtx.LINK_STATUS)) {
      glCtx.deleteProgram(p);
      return null;
    }
    glCtx.useProgram(p);
    const buffer = glCtx.createBuffer();
    glCtx.bindBuffer(glCtx.ARRAY_BUFFER, buffer);
    glCtx.bufferData(glCtx.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), glCtx.STATIC_DRAW);
    const loc = glCtx.getAttribLocation(p, 'a');
    glCtx.enableVertexAttribArray(loc);
    glCtx.vertexAttribPointer(loc, 2, glCtx.FLOAT, false, 0, 0);
    const u: Record<string, WebGLUniformLocation | null> = {};
    for (const n of ['uRes', 'uDpr', 'uS', 'uTime', 'uPill', 'uFill', 'uBlob', 'uSy', 'uRip', 'uMouse', 'uDark', 'uAmb', 'uHasRip', 'uHasSat', 'uDropBox', 'uFillTopL', 'uFillBotL', 'uFillTopD', 'uFillBotD', 'uRimL']) {
      u[n] = glCtx.getUniformLocation(p, n);
    }
    lastViewportW = -1;
    lastViewportH = -1;
    return { gl: glCtx, program: p, buffer, u };
  }

  let btnEl = $state<HTMLButtonElement | null>(null);
  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let knobEl = $state<HTMLSpanElement | null>(null);
  let fillEl = $state<HTMLSpanElement | null>(null);
  let iconEl = $state<HTMLSpanElement | null>(null);
  let offIconEl: HTMLElement | null = null;
  let onIconEl: HTMLElement | null = null;
  let glMode = $state<'on' | 'off'>('off');
  let mounted = false;
  let glInitTimer: ReturnType<typeof setTimeout> | null = null;
  let notifyRaf = 0;

  const blobsBuf = new Float32Array(24);
  const ripsBuf = new Float32Array(16);
  let lastViewportW = -1;
  let lastViewportH = -1;
  let cachedBtnLeft = 0;
  let cachedBtnTop = 0;
  let cachedHasBtnRect = false;

  function releaseGL(loseCtx = false) {
    const glc = s.glc;
    s.glc = null;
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

  function ensureGL() {
    if (glInitTimer) {
      clearTimeout(glInitTimer);
      glInitTimer = null;
    }
    if (!mounted || s.glc || !canvasEl) return;
    s.glc = initGL(canvasEl);
    glMode = s.glc ? 'on' : 'off';
    draw();
  }

  const g = $derived(geometry(size));

  const s = {
    a: { x: 0, v: 0 } as Body,
    b: { x: 0, v: 0 } as Body,
    lead: 0 as 0 | 1,
    lagUntil: 0,
    sy: { s: 1, v: 0 },
    q: 0,
    qT: 0,
    sats: [] as Sat[],
    rips: [] as Rip[],
    fill: { x: 0, v: 0 } as Body,
    on: false,
    g: geometry(34),
    mouse: { x: 0, y: 0, s: 0, on: false },
    drag: { id: -1, startX: 0, grab: 0, moved: false, x: 0 },
    suppressClick: false,
    moving: false,
    split: false,
    ready: false,
    visible: true,
    reduce: false,
    raf: 0,
    last: 0,
    time: 0,
    glc: null as GLC | null,
    dark: 0,
  };

  function draw() {
    const G = s.g;
    const head = s.lead === 0 ? s.a : s.b;
    const tail = s.lead === 0 ? s.b : s.a;
    const sep = Math.abs(head.x - tail.x);
    const thin = Math.min(sep / (1.7 * G.r), 1);
    if (s.glc) {
      const { gl: c, u } = s.glc;
      const S = G.S;
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      if (lastViewportW !== c.drawingBufferWidth || lastViewportH !== c.drawingBufferHeight) {
        lastViewportW = c.drawingBufferWidth;
        lastViewportH = c.drawingBufferHeight;
        c.viewport(0, 0, lastViewportW, lastViewportH);
      }
      c.uniform2f(u.uRes, G.w + G.PAD * 2, G.h + G.PAD * 2);
      c.uniform1f(u.uDpr, dpr);
      c.uniform1f(u.uS, S);
      c.uniform1f(u.uTime, s.time);
      c.uniform4f(u.uPill, G.PAD / S, G.PAD / S, G.w / S, G.h / S);
      const amp = s.reduce ? 0 : Math.min((Math.abs(s.fill.v) / S) * 0.004, 2.6) + 0.35;
      const fz = Math.max(0, Math.min(1, (s.fill.x - G.PAD) / G.w));
      c.uniform4f(u.uFill, s.fill.x / S, amp, fz, 0);

      blobsBuf.fill(0);
      const hx = head.x / S;
      const hy = G.cy / S;
      const hq = (s.q * (1 - 0.25 * thin)) / S;
      const hr = (G.r * (1 - 0.12 * thin)) / S;
      const tx = tail.x / S;
      const tq = (s.q * (1 - 0.8 * thin)) / S;
      const tr = (G.r * (1 - 0.55 * thin)) / S;
      blobsBuf[0] = hx;
      blobsBuf[1] = hy;
      blobsBuf[2] = hq;
      blobsBuf[3] = hr;
      blobsBuf[4] = tx;
      blobsBuf[5] = hy;
      blobsBuf[6] = tq;
      blobsBuf[7] = tr;

      let minX = Math.min(hx - hq - hr, tx - tq - tr);
      let maxX = Math.max(hx + hq + hr, tx + tq + tr);
      let minY = hy - Math.max(hr, tr);
      let maxY = hy + Math.max(hr, tr);

      const satCount = Math.min(s.sats.length, 4);
      for (let i = 0; i < satCount; i++) {
        const d = s.sats[i];
        const base = 8 + i * 4;
        const dx = d.x / S;
        const dy = d.y / S;
        const dr = d.r / S;
        blobsBuf[base] = dx;
        blobsBuf[base + 1] = dy;
        blobsBuf[base + 2] = 0;
        blobsBuf[base + 3] = dr;
        if (dx - dr < minX) minX = dx - dr;
        if (dx + dr > maxX) maxX = dx + dr;
        if (dy - dr < minY) minY = dy - dr;
        if (dy + dr > maxY) maxY = dy + dr;
      }
      c.uniform4fv(u.uBlob, blobsBuf);
      c.uniform1f(u.uSy, s.sy.s);
      c.uniform1f(u.uHasSat, satCount > 0 ? 1 : 0);
      c.uniform4f(u.uDropBox, minX - 24, minY - 24, maxX + 24, maxY + 24);

      ripsBuf.fill(0);
      const ripStart = Math.max(0, s.rips.length - 4);
      for (let i = ripStart; i < s.rips.length; i++) {
        const p = s.rips[i];
        const base = (i - ripStart) * 4;
        ripsBuf[base] = p.x / S;
        ripsBuf[base + 1] = p.y / S;
        ripsBuf[base + 2] = p.age;
        ripsBuf[base + 3] = p.amp;
      }
      c.uniform4fv(u.uRip, ripsBuf);
      c.uniform3f(u.uMouse, s.mouse.x / S, s.mouse.y / S, s.mouse.s);
      c.uniform1f(u.uDark, s.dark);
      c.uniform1f(u.uAmb, s.reduce ? 0 : 1);
      c.uniform1f(u.uHasRip, s.rips.length > 0 ? 1 : 0);
      const ac = accent ?? DEFAULT_TOGGLE_ACCENT;
      c.uniform3f(u.uFillTopL, ac.toggleTopL[0], ac.toggleTopL[1], ac.toggleTopL[2]);
      c.uniform3f(u.uFillBotL, ac.toggleBotL[0], ac.toggleBotL[1], ac.toggleBotL[2]);
      c.uniform3f(u.uFillTopD, ac.toggleTopD[0], ac.toggleTopD[1], ac.toggleTopD[2]);
      c.uniform3f(u.uFillBotD, ac.toggleBotD[0], ac.toggleBotD[1], ac.toggleBotD[2]);
      c.uniform3f(u.uRimL, ac.pillRimL[0], ac.pillRimL[1], ac.pillRimL[2]);
      c.clearColor(0, 0, 0, 0);
      c.clear(c.COLOR_BUFFER_BIT);
      c.drawArrays(c.TRIANGLES, 0, 3);
    } else {
      if (knobEl) {
        const left = Math.min(head.x, tail.x) - s.q - G.r - G.PAD;
        knobEl.style.width = `${sep + 2 * (s.q + G.r)}px`;
        knobEl.style.top = `${G.pad}px`;
        knobEl.style.height = `${G.r * 2}px`;
        knobEl.style.transform = `translateX(${left}px) scaleY(${s.sy.s})`;
      }
      if (fillEl) fillEl.style.width = `${Math.max(0, Math.min(G.w - 4, s.fill.x - G.PAD - 2))}px`;
    }

    if (iconEl) {
      const cx = head.x * 0.7 + tail.x * 0.3;
      const t = Math.max(0, Math.min(1, (cx - G.xOff) / (G.xOn - G.xOff)));
      const box = G.r * 1.05;
      const roll = (x: number) => (s.reduce ? 0 : ((cx - x) / G.r) * 57.3);
      iconEl.style.transform = `translate(${cx - G.PAD - box / 2}px,${G.cy - G.PAD - box / 2}px) scale(${s.sy.s * (1 + (s.q / G.r) * 0.25)},${1 / s.sy.s})`;
      const offIcon = offIconEl ?? (iconEl.children[0] as HTMLElement | undefined);
      const onIcon = onIconEl ?? (iconEl.children[1] as HTMLElement | undefined);
      const a = 1 - Math.max(0, Math.min(1, (t - 0.25) / 0.3));
      const b = Math.max(0, Math.min(1, (t - 0.5) / 0.3));
      if (offIcon) {
        offIcon.style.opacity = String(a);
        offIcon.style.transform = `rotate(${roll(G.xOff)}deg) scale(${0.4 + 0.6 * a})`;
      }
      if (onIcon) {
        onIcon.style.opacity = String(b);
        onIcon.style.transform = `rotate(${roll(G.xOn)}deg) scale(${0.4 + 0.6 * b})`;
      }
    }
  }

  function step(dt: number, now: number) {
    const G = s.g;
    const S = G.S;
    s.time = (s.time + dt) % 62.8318;
    s.q += (s.qT - s.q) * Math.min(1, dt * 14);
    const home = s.on ? G.xOn : G.xOff;
    const dragging = s.drag.id !== -1 && s.drag.moved;
    const hT = dragging ? s.drag.x : home;
    const bodies = [s.a, s.b];
    const fillT = s.on ? G.PAD + G.w + 6 : G.PAD - 6;
    let still = true;

    if (s.reduce) {
      s.a.x = s.b.x = hT;
      s.a.v = s.b.v = 0;
      s.sy.s = 1;
      s.sy.v = 0;
      s.sats = [];
      s.fill.x = fillT;
      s.fill.v = 0;
    } else {
      bodies.forEach((B, i) => {
        const lead = i === s.lead;
        const T = lead ? hT : dragging ? home + (hT - home) * 0.06 : home;
        const k = lead ? 260 : dragging ? 150 : 72;
        const c = lead ? 28 : 13;
        const f = !lead && now < s.lagUntil ? 0.06 : 1;
        B.v += (k * (T - B.x) - c * B.v) * dt * f;
        B.x += B.v * dt;
        const lo = G.xOff + s.q - 2;
        const hi = G.xOn - s.q + 2;
        if (B.x < lo || B.x > hi) {
          s.sy.v -= Math.min(Math.abs(B.v) / S, 900) * 0.0018;
          B.x = Math.max(lo, Math.min(hi, B.x));
          B.v *= -0.25;
        }
        if (Math.abs(T - B.x) > 0.3 || Math.abs(B.v) > 3) still = false;
      });
      const L = bodies[s.lead];
      const syT = 1 - 0.18 * Math.min(Math.abs(L.v) / S / 1500, 1);
      s.sy.v += (280 * (syT - s.sy.s) - 9 * s.sy.v) * dt;
      s.sy.s += s.sy.v * dt;
      if (Math.abs(s.sy.s - 1) > 0.002 || Math.abs(s.sy.v) > 0.02) still = false;

      const sep = Math.abs(s.a.x - s.b.x);
      if (!s.split && (s.moving || dragging) && sep > G.r * 1.6 && s.sats.length < 4) {
        s.split = true;
        const lo = bodies[1 - s.lead];
        const hi = bodies[s.lead];
        [0.38, 0.62].forEach((t, j) => {
          s.sats.push({
            x: lo.x + (hi.x - lo.x) * t,
            y: G.cy + (Math.random() - 0.5) * G.r * 0.4,
            vx: (lo.v + hi.v) * 0.4,
            vy: (Math.random() - 0.5) * 50 * S,
            r: G.r * (0.36 - j * 0.06),
            k: 60 + Math.random() * 70,
          });
        });
      }
      const sink = bodies[s.lead].x;
      let writeSat = 0;
      for (let i = 0; i < s.sats.length; i++) {
        const d = s.sats[i];
        d.vx += (d.k * (sink - d.x) - 9 * d.vx) * dt;
        d.vy += (90 * (G.cy - d.y) - 7 * d.vy) * dt;
        d.x += d.vx * dt;
        d.y += d.vy * dt;
        d.x = Math.max(G.xOff - G.r + d.r, Math.min(G.xOn + G.r - d.r, d.x));
        d.y = Math.max(G.cy - G.r + d.r, Math.min(G.cy + G.r - d.r, d.y));
        if (Math.abs(sink - d.x) < G.r * 0.55) d.r -= dt * 30 * S;
        if (d.r > 0.6 * S) s.sats[writeSat++] = d;
      }
      s.sats.length = writeSat;
      if (writeSat > 0) still = false;

      s.fill.v += (70 * (fillT - s.fill.x) - 12 * s.fill.v) * dt;
      s.fill.x += s.fill.v * dt;
      if (Math.abs(fillT - s.fill.x) > 0.3 || Math.abs(s.fill.v) > 2) still = false;
    }

    if (dragging) still = false;
    if (s.moving && still) {
      s.moving = false;
      if (!s.reduce) {
        if (s.rips.length >= 4) s.rips.shift();
        s.rips.push({ x: home, y: G.cy, age: 0, amp: s.split ? 1.1 : 0.6 });
      }
    }
    let writeRip = 0;
    for (let i = 0; i < s.rips.length; i++) {
      const p = s.rips[i];
      p.age += dt;
      if (p.age < 1.5) s.rips[writeRip++] = p;
    }
    s.rips.length = writeRip;
    s.mouse.s += ((s.mouse.on ? 1 : 0) - s.mouse.s) * Math.min(1, dt * 7);
  }

  function loop() {
    if (s.raf) return;
    s.last = performance.now();
    const tick = (now: number) => {
      const dt = Math.min((now - s.last) / 1000, 1 / 30);
      s.last = now;
      step(dt, now);
      draw();
      const busy =
        s.moving ||
        s.drag.id !== -1 ||
        s.rips.length > 0 ||
        s.sats.length > 0 ||
        s.mouse.s > 0.01 ||
        s.mouse.on;
      if (s.visible && busy) s.raf = requestAnimationFrame(tick);
      else s.raf = 0;
    };
    s.raf = requestAnimationFrame(tick);
  }

  function goTo(on: boolean, lag = true) {
    if (s.on === on) return;
    s.on = on;
    const target = on ? s.g.xOn : s.g.xOff;
    s.lead = Math.abs(target - s.a.x) >= Math.abs(target - s.b.x) ? 0 : 1;
    if (lag) s.lagUntil = performance.now() + 90;
    s.moving = true;
    s.split = false;
    loop();
  }

  function commit(on: boolean) {
    if (s.on === on) return;
    goTo(on, s.drag.id === -1);
    try { if (navigator.vibrate && s.drag.id !== -1) navigator.vibrate(8); } catch {}
    if (notifyRaf) cancelAnimationFrame(notifyRaf);
    notifyRaf = requestAnimationFrame(() => {
      notifyRaf = 0;
      onCheckedChange?.(s.on);
    });
  }

  onMount(() => {
    mounted = true;
    s.reduce = motionReduced || !!window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
    if (iconEl) {
      offIconEl = (iconEl.children[0] as HTMLElement | undefined) ?? null;
      onIconEl = (iconEl.children[1] as HTMLElement | undefined) ?? null;
    }
    // Defer WebGL shader compile past initial tab-transition frames so rapid navbar taps never stall or leak contexts
    glInitTimer = setTimeout(ensureGL, 140);
    const onLost = (e: Event) => { e.preventDefault(); s.glc = null; glMode = 'off'; };
    const onRestored = () => {
      if (!mounted || !canvasEl) return;
      s.glc = initGL(canvasEl);
      glMode = s.glc ? 'on' : 'off';
      draw();
    };
    canvasEl?.addEventListener('webglcontextlost', onLost);
    canvasEl?.addEventListener('webglcontextrestored', onRestored);

    const io = typeof IntersectionObserver !== 'undefined'
      ? new IntersectionObserver(([entry]) => {
          s.visible = entry.isIntersecting;
          if (s.visible && (s.moving || s.rips.length > 0 || s.sats.length > 0)) loop();
        })
      : null;
    if (btnEl && io) io.observe(btnEl);

    const onVis = () => {
      s.visible = document.visibilityState === 'visible';
      if (s.visible && (s.moving || s.rips.length > 0 || s.sats.length > 0)) loop();
    };
    document.addEventListener('visibilitychange', onVis);

    return () => {
      mounted = false;
      if (glInitTimer) {
        clearTimeout(glInitTimer);
        glInitTimer = null;
      }
      if (notifyRaf) {
        cancelAnimationFrame(notifyRaf);
        notifyRaf = 0;
      }
      canvasEl?.removeEventListener('webglcontextlost', onLost);
      canvasEl?.removeEventListener('webglcontextrestored', onRestored);
      io?.disconnect();
      document.removeEventListener('visibilitychange', onVis);
      cancelAnimationFrame(s.raf);
      s.raf = 0;
      releaseGL(true);
    };
  });

  $effect(() => {
    const nextG = geometry(size);
    s.g = nextG;
    if (!s.ready) {
      s.on = untrack(() => checked);
      s.ready = true;
    }
    s.a.x = s.b.x = s.on ? nextG.xOn : nextG.xOff;
    s.a.v = s.b.v = 0;
    s.fill.x = s.on ? nextG.PAD + nextG.w + 6 : nextG.PAD - 6;
    if (iconEl) {
      const box = `${nextG.r * 1.05}px`;
      iconEl.style.width = box;
      iconEl.style.height = box;
    }
    if (canvasEl) {
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      const W = nextG.w + nextG.PAD * 2;
      const Hh = nextG.h + nextG.PAD * 2;
      canvasEl.width = Math.round(W * dpr);
      canvasEl.height = Math.round(Hh * dpr);
      canvasEl.style.width = `${W}px`;
      canvasEl.style.height = `${Hh}px`;
      canvasEl.style.left = canvasEl.style.top = `${-nextG.PAD}px`;
    }
    draw();
  });

  $effect(() => {
    s.dark = tone === 'dark' ? 1 : 0;
    void accent;
    s.reduce = motionReduced || (typeof window !== 'undefined' && !!window.matchMedia?.('(prefers-reduced-motion: reduce)').matches);
    if (s.ready && s.drag.id === -1) goTo(checked);
    if (!s.raf) draw();
  });

  const localX = (clientX: number, refresh = false) => {
    if (refresh || !cachedHasBtnRect) {
      const r = btnEl?.getBoundingClientRect();
      if (r) {
        cachedBtnLeft = r.left;
        cachedBtnTop = r.top;
        cachedHasBtnRect = true;
      }
    }
    return clientX - cachedBtnLeft + s.g.PAD;
  };

  function onPointerDown(e: PointerEvent) {
    if (disabled || (e.pointerType === 'mouse' && e.button !== 0)) return;
    ensureGL();
    const x = localX(e.clientX, true);
    const head = s.lead === 0 ? s.a : s.b;
    s.drag = { id: e.pointerId, startX: x, grab: x - head.x, moved: false, x: head.x };
    s.suppressClick = false;
    s.qT = s.g.r * 0.32;
    if (!s.reduce) {
      s.sy.v -= 1.2;
      if (cachedHasBtnRect) {
        if (s.rips.length >= 4) s.rips.shift();
        s.rips.push({ x, y: e.clientY - cachedBtnTop + s.g.PAD, age: 0, amp: 0.7 });
      }
    }
    try { (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId); } catch {}
    loop();
  }

  function onPointerMove(e: PointerEvent) {
    const G = s.g;
    if (e.pointerType === 'mouse') {
      const x = localX(e.clientX);
      s.mouse.x = x;
      s.mouse.y = e.clientY - cachedBtnTop + G.PAD;
      s.mouse.on = true;
    }
    if (s.drag.id === e.pointerId) {
      const x = localX(e.clientX);
      if (!s.drag.moved && Math.abs(x - s.drag.startX) > 4) {
        s.drag.moved = true;
        s.suppressClick = true;
        s.lead = Math.abs(x - s.a.x) <= Math.abs(x - s.b.x) ? 0 : 1;
        s.lagUntil = 0;
        s.split = false;
        s.moving = true;
      }
      if (s.drag.moved) {
        s.drag.x = Math.max(G.xOff - G.r * 0.3, Math.min(G.xOn + G.r * 0.3, x - s.drag.grab));
        const t = (s.drag.x - G.xOff) / (G.xOn - G.xOff);
        if (!s.on && t > 0.68) {
          s.split = false;
          commit(true);
          if (s.rips.length >= 4) s.rips.shift();
          s.rips.push({ x: G.xOn, y: G.cy, age: 0, amp: 0.9 });
        } else if (s.on && t < 0.32) {
          s.split = false;
          commit(false);
          if (s.rips.length >= 4) s.rips.shift();
          s.rips.push({ x: G.xOff, y: G.cy, age: 0, amp: 0.9 });
        }
      }
    }
    loop();
  }

  function endDrag(e: PointerEvent) {
    if (s.drag.id !== e.pointerId) return;
    s.drag.id = -1;
    s.qT = 0;
    s.moving = true;
    loop();
  }

  function onClick() {
    if (disabled) return;
    if (s.suppressClick) {
      s.suppressClick = false;
      return;
    }
    commit(!s.on);
  }

  function onKeyDown(e: KeyboardEvent) {
    if (disabled) return;
    if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') {
      e.preventDefault();
      commit(e.key === 'ArrowRight');
    }
  }
</script>

<button
  bind:this={btnEl}
  type="button"
  role="switch"
  aria-checked={checked}
  aria-label={label}
  {disabled}
  class={`nimbus-toggle ${className}`.trim()}
  data-tone={tone}
  data-gl={glMode}
  data-state={checked ? 'on' : 'off'}
  style:width={`${g.w}px`}
  style:height={`${g.h}px`}
  onclick={onClick}
  onkeydown={onKeyDown}
  onpointerdown={onPointerDown}
  onpointermove={onPointerMove}
  onpointerup={endDrag}
  onpointercancel={endDrag}
  onpointerleave={() => {
    if (s.mouse.on || s.mouse.s > 0.01) {
      s.mouse.on = false;
      loop();
    }
  }}
>
  <span class="nt-glass" aria-hidden="true"></span>
  <canvas class="nt-water" bind:this={canvasEl} aria-hidden="true"></canvas>
  <span class="nt-fill" bind:this={fillEl} aria-hidden="true"></span>
  <span class="nt-knob" bind:this={knobEl} aria-hidden="true"></span>
  <span class="nt-icon" bind:this={iconEl} aria-hidden="true">
    <span>
      <svg viewBox="0 0 24 24" width="100%" height="100%" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
        <circle cx="12" cy="12" r="4.2" />
        <path d="M12 2.8v2.1M12 19.1v2.1M2.8 12h2.1M19.1 12h2.1M5.5 5.5 7 7M17 17l1.5 1.5M5.5 18.5 7 17M17 7l1.5-1.5" />
      </svg>
    </span>
    <span>
      <svg viewBox="0 0 24 24" width="100%" height="100%" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
        <path d="M20 14.6A8.3 8.3 0 1 1 9.4 4a6.6 6.6 0 0 0 10.6 10.6Z" />
      </svg>
    </span>
  </span>
</button>

<style>
  .nimbus-toggle {
    --t-tint: rgba(255, 255, 255, 0.24);
    --t-rim: rgba(255, 255, 255, 0.85);
    --t-ico-off: var(--mote-accent, #34614B);
    --t-ico-on: #141816;
    position: relative;
    display: inline-block;
    flex: none;
    padding: 0;
    margin: 0;
    border: 0;
    background: none;
    border-radius: 999px;
    cursor: pointer;
    isolation: isolate;
    contain: layout style;
    vertical-align: middle;
    touch-action: pan-y;
    -webkit-tap-highlight-color: transparent;
    user-select: none;
    -webkit-user-select: none;
    outline: none;
  }

  .nimbus-toggle[data-tone='dark'] {
    --t-tint: rgba(11, 13, 12, 0.42);
    --t-rim: rgba(229, 235, 231, 0.26);
    --t-ico-off: var(--mote-accent, #74B093);
    --t-ico-on: #E5EBE7;
  }

  .nimbus-toggle:focus-visible {
    outline: 2px solid var(--mote-accent, #74B093);
    outline-offset: 3px;
  }

  .nimbus-toggle:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }

  .nt-glass {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    z-index: -2;
    overflow: hidden;
    background: var(--t-tint);
    box-shadow:
      inset 0 2px 5px rgba(20, 24, 22, 0.14),
      inset 0 -1px 1px var(--t-rim),
      inset 0 0 0 1px rgba(255, 255, 255, 0.28),
      0 1px 0 rgba(255, 255, 255, 0.45),
      0 8px 18px -12px rgba(20, 24, 22, 0.32);
  }

  .nimbus-toggle[data-tone='dark'] .nt-glass {
    box-shadow:
      inset 0 2px 6px rgba(0, 0, 0, 0.35),
      inset 0 -1px 1px var(--t-rim),
      inset 0 0 0 1px rgba(255, 255, 255, 0.14),
      0 8px 18px -12px rgba(0, 0, 0, 0.65);
  }

  .nt-water {
    position: absolute;
    z-index: -1;
    pointer-events: none;
    contain: strict;
    transform: translateZ(0);
  }

  .nimbus-toggle[data-gl='off'] .nt-water {
    display: none;
  }

  .nt-fill,
  .nt-knob {
    display: none;
    position: absolute;
    pointer-events: none;
    border-radius: 999px;
    will-change: transform, width;
  }

  .nimbus-toggle[data-gl='off'] .nt-fill,
  .nimbus-toggle[data-gl='off'] .nt-knob {
    display: block;
  }

  .nt-fill {
    z-index: -1;
    left: 2px;
    top: 2px;
    bottom: 2px;
    background: linear-gradient(180deg, var(--mote-accent, #74B093), var(--mote-btn-bg, #34614B));
    opacity: 0.85;
  }

  .nt-knob {
    z-index: 0;
    left: 0;
    background:
      radial-gradient(120% 140% at 30% 0%, rgba(255, 255, 255, 0.95), rgba(255, 255, 255, 0) 60%),
      rgba(243, 245, 243, 0.90);
    box-shadow:
      inset 0 1px 1px #FFFFFF,
      inset 0 -2px 5px rgba(var(--mote-brand-rgb, 78, 133, 107), 0.18),
      inset 0 0 0 1px rgba(255, 255, 255, 0.6),
      0 4px 10px -3px rgba(20, 24, 22, 0.30);
  }

  .nimbus-toggle[data-tone='dark'] .nt-knob {
    background:
      radial-gradient(120% 140% at 30% 0%, rgba(255, 255, 255, 0.45), rgba(255, 255, 255, 0) 60%),
      rgba(229, 235, 231, 0.64);
    box-shadow:
      inset 0 1px 1px rgba(255, 255, 255, 0.7),
      inset 0 0 0 1px rgba(var(--mote-accent-bright-rgb, 134, 199, 170), 0.28),
      0 4px 10px -3px rgba(0, 0, 0, 0.6);
  }

  .nimbus-toggle[data-tone='dark'] .nt-fill {
    background: linear-gradient(180deg, var(--mote-btn-top, #5D9B7E), var(--mote-btn-bg, #34614B));
  }

  .nt-icon {
    position: absolute;
    left: 0;
    top: 0;
    z-index: 1;
    pointer-events: none;
    will-change: transform;
  }

  .nt-icon > span {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
  }

  .nt-icon svg {
    display: block;
    width: 100%;
    height: 100%;
  }

  .nt-icon > span:first-child {
    color: var(--t-ico-off);
  }

  .nt-icon > span:last-child {
    color: var(--t-ico-on);
  }
</style>
