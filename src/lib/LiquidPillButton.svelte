<script lang="ts">
  import { onMount } from 'svelte';
  import type { Snippet } from 'svelte';
  import type { MouseEventHandler } from 'svelte/elements';
  import { theme } from '../state/theme.svelte';

  let {
    type = 'button',
    disabled = false,
    fullWidth = false,
    className = '',
    ariaLabel,
    style,
    onclick,
    children,
  }: {
    type?: 'button' | 'submit' | 'reset';
    disabled?: boolean;
    fullWidth?: boolean;
    className?: string;
    ariaLabel?: string;
    style?: string;
    onclick?: MouseEventHandler<HTMLButtonElement>;
    children: Snippet;
  } = $props();

  const PAD = 10;
  const VERT = `attribute vec2 a;void main(){gl_Position=vec4(a,0.,1.);}`;
  const FRAG = `precision mediump float;
uniform vec2 uRes;uniform float uDpr;uniform float uTime;uniform vec4 uPill;
uniform vec4 uBlob0;uniform float uDark;
uniform vec3 uCol0;uniform vec3 uCol1;uniform vec3 uRimL;uniform vec3 uRimD;
float sdRB(vec2 p,vec2 b,float r){vec2 q=abs(p)-b+r;return length(max(q,0.))+min(max(q.x,q.y),0.)-r;}
float sdCap(vec2 p,vec4 B){p-=B.xy;p.x=max(abs(p.x)-B.z,0.);return length(p)-B.w;}
float pillD(vec2 p){vec2 h=uPill.zw*.5;return sdRB(p-uPill.xy-h,h,h.y);}
float lens(float d,float w){float t=clamp(-d/w,0.,1.);return sqrt(1.-(1.-t)*(1.-t));}
float caus(vec2 p,float t){vec2 q=p;float c=0.;for(int i=0;i<2;i++){q+=vec2(sin(q.y*1.1+t),cos(q.x*1.3-t*.7))*.6;c+=1./(1.+14.*abs(sin(q.x)*sin(q.y)));}return c*.5;}
void main(){
 vec2 p=vec2(gl_FragCoord.x,uRes.y*uDpr-gl_FragCoord.y)/uDpr;
 float dd=sdCap(p,uBlob0);
 if(dd>=12.){gl_FragColor=vec4(0.);return;}
 float dp=pillD(p);
 float pw=uPill.w*.36;
 float h0=lens(dp,pw)*2.4+lens(dd,11.)*7.5;
 float hx=lens(pillD(p+vec2(1.,0.)),pw)*2.4+lens(sdCap(p+vec2(1.,0.),uBlob0),11.)*7.5;
 float hy=lens(pillD(p+vec2(0.,1.)),pw)*2.4+lens(sdCap(p+vec2(0.,1.),uBlob0),11.)*7.5;
 float dm=dd<1.5?smoothstep(1.,-1.,dd):0.;
 float sh=smoothstep(9.,-9.,sdCap(p-vec2(0.,5.),uBlob0))*(1.-dm)*(.14+.10*uDark);
 vec3 c=mix(uCol0*.22,vec3(0.),uDark)*sh;
 float a=sh;
 if(dm>.001){
  vec3 n=normalize(vec3(h0-hx,h0-hy,1.));
  vec3 V=vec3(0.,0.,1.);
  float spec=pow(max(dot(reflect(-normalize(vec3(-.45,-.8,.85)),n),V),0.),70.);
  float spec2=pow(max(dot(reflect(-normalize(vec3(.6,.75,.7)),n),V),0.),22.)*.3;
  float th=lens(dd,11.);
  float cs=th>.001?caus((p+n.xy*th*18.)*.085,uTime*.9):0.;
  float rim=dm*(1.-smoothstep(0.,8.,-dd));
  float cres=dm*smoothstep(.12,.55,dot(n.xy,normalize(vec2(.55,.85))))*smoothstep(0.,3.,-dd);
  float body=.5+.5*clamp(-n.y*3.,-1.,1.);
  vec3 lightCol=mix(uCol0,uCol1,body*.78);
  vec3 darkCol=mix(vec3(.845,.890,.865),vec3(.975,.988,.980),body*.78);
  vec3 dc=mix(lightCol,darkCol,uDark);
  float da=dm*(.85+.09*body);
  vec3 lc=mix(uRimL,uRimD,uDark);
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

  let btnEl = $state<HTMLButtonElement>();
  let canvasEl = $state<HTMLCanvasElement>();
  let glReady = $state(false);
  let glCtx: {
    gl: WebGLRenderingContext;
    program: WebGLProgram;
    buffer: WebGLBuffer | null;
    u: Record<string, WebGLUniformLocation | null>;
  } | null = null;
  let btnW = 0;
  let btnH = 0;

  function initGL(canvas: HTMLCanvasElement) {
    const gl = canvas.getContext('webgl', {
      premultipliedAlpha: true,
      alpha: true,
      antialias: false,
      depth: false,
      stencil: false,
      preserveDrawingBuffer: false,
    });
    if (!gl) return null;
    const sh = (t: number, src: string) => {
      const s = gl.createShader(t);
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
    for (const n of ['uRes', 'uDpr', 'uTime', 'uPill', 'uBlob0', 'uDark', 'uCol0', 'uCol1', 'uRimL', 'uRimD']) {
      u[n] = gl.getUniformLocation(p, n);
    }
    return { gl, program: p, buffer, u };
  }

  function renderOnce() {
    if (!glCtx || !canvasEl || btnW <= 0 || btnH <= 0) return;
    const { gl, u } = glCtx;
    const dpr = Math.min(window.devicePixelRatio || 1, 1.5);
    const W = btnW + PAD * 2;
    const H = btnH + PAD * 2;
    const pw = Math.round(W * dpr);
    const ph = Math.round(H * dpr);
    if (canvasEl.width !== pw || canvasEl.height !== ph) {
      canvasEl.width = pw;
      canvasEl.height = ph;
      canvasEl.style.width = `${W}px`;
      canvasEl.style.height = `${H}px`;
    }
    const r = Math.max(4, btnH * 0.5);
    const q = Math.max(0, btnW * 0.5 - r);
    const cx = PAD + btnW * 0.5;
    const cy = PAD + btnH * 0.5;
    const ac = theme.accentConfig;

    gl.viewport(0, 0, gl.drawingBufferWidth, gl.drawingBufferHeight);
    gl.uniform2f(u.uRes, W, H);
    gl.uniform1f(u.uDpr, dpr);
    gl.uniform1f(u.uTime, 1.8);
    gl.uniform4f(u.uPill, PAD, PAD, btnW, btnH);
    gl.uniform4f(u.uBlob0, cx, cy, q, r);
    gl.uniform1f(u.uDark, theme.themeMode === 'dark' ? 1 : 0);
    gl.uniform3f(u.uCol0, ac.pillLight0[0], ac.pillLight0[1], ac.pillLight0[2]);
    gl.uniform3f(u.uCol1, ac.pillLight1[0], ac.pillLight1[1], ac.pillLight1[2]);
    gl.uniform3f(u.uRimL, ac.pillRimL[0], ac.pillRimL[1], ac.pillRimL[2]);
    gl.uniform3f(u.uRimD, ac.pillRimD[0], ac.pillRimD[1], ac.pillRimD[2]);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }

  function measureAndRender() {
    if (!btnEl) return;
    const rect = btnEl.getBoundingClientRect();
    btnW = rect.width;
    btnH = rect.height;
    renderOnce();
  }

  onMount(() => {
    if (canvasEl) {
      glCtx = initGL(canvasEl);
      glReady = glCtx !== null;
    }
    measureAndRender();
    const ro = typeof ResizeObserver !== 'undefined' && btnEl ? new ResizeObserver(measureAndRender) : null;
    if (ro && btnEl) ro.observe(btnEl);
    return () => {
      ro?.disconnect();
      if (glCtx) {
        const { gl, program, buffer } = glCtx;
        glCtx = null;
        try {
          if (!gl.isContextLost()) {
            if (buffer) gl.deleteBuffer(buffer);
            gl.deleteProgram(program);
            gl.getExtension('WEBGL_lose_context')?.loseContext();
          }
        } catch {}
      }
    };
  });

  $effect(() => {
    void theme.themeMode;
    void theme.accentConfig;
    renderOnce();
  });
</script>

<button
  bind:this={btnEl}
  {type}
  {disabled}
  aria-label={ariaLabel}
  {style}
  class={`liquid-pill-btn ${fullWidth ? 'full-width' : ''} ${glReady ? 'gl-on' : 'gl-off'} ${className}`.trim()}
  {onclick}
>
  <canvas class="lpb-canvas" bind:this={canvasEl} aria-hidden="true"></canvas>
  <span class="lpb-label">
    {@render children()}
  </span>
</button>

<style>
  .liquid-pill-btn {
    position: relative;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-height: 46px;
    padding: 0 24px;
    border: 0;
    border-radius: 999px;
    overflow: visible;
    isolation: isolate;
    cursor: pointer;
    background: transparent;
    color: #0B0D0C;
    font-size: 13.5px;
    font-weight: 500;
    letter-spacing: 0.015em;
    transition: transform 140ms cubic-bezier(0.22, 1, 0.36, 1);
    -webkit-tap-highlight-color: transparent;
  }

  .liquid-pill-btn.gl-off {
    background: linear-gradient(180deg, #F4F7F5 0%, #DCE5E0 100%);
    box-shadow: inset 0 1px 1px #FFFFFF, 0 6px 16px -6px rgba(0, 0, 0, 0.45);
  }

  :global(:root[data-theme='light']) .liquid-pill-btn {
    color: #F3F5F3;
  }

  :global(:root[data-theme='light']) .liquid-pill-btn.gl-off {
    background: var(--mote-btn-bg);
    box-shadow: inset 0 1px 1px rgba(255, 255, 255, 0.3), 0 6px 16px -6px rgba(var(--mote-btn-rgb, 52, 97, 75), 0.4);
  }

  .liquid-pill-btn:active:not(:disabled) {
    transform: scale(0.955);
  }

  .liquid-pill-btn:disabled {
    opacity: 0.42;
    cursor: not-allowed;
  }

  .liquid-pill-btn.full-width {
    width: 100%;
  }

  .lpb-canvas {
    position: absolute;
    left: -10px;
    top: -10px;
    z-index: 0;
    pointer-events: none;
    contain: strict;
    transform: translateZ(0);
  }

  .liquid-pill-btn.gl-off .lpb-canvas {
    display: none;
  }

  .lpb-label {
    position: relative;
    z-index: 1;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    white-space: nowrap;
  }
</style>
