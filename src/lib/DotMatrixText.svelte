<script lang="ts">
  let {
    value,
    height = 28,
    color = 'currentColor',
    unit = '',
  }: {
    value: string | number;
    height?: number;
    color?: string;
    unit?: string;
  } = $props();

  const GLYPHS: Record<string, number[]> = {
    '0': [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
    '1': [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
    '2': [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
    '3': [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
    '4': [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
    '5': [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
    '6': [0b01110, 0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
    '7': [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
    '8': [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
    '9': [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110],
    ':': [0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000],
    '.': [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100],
    '+': [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000],
    '-': [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
    '%': [0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011],
    'm': [0b00000, 0b00000, 0b11010, 0b10101, 0b10101, 0b10001, 0b10001],
    'h': [0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b10001],
    ' ': [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000],
  };

  const PITCH = 1.4;
  const CHAR_ADVANCE = 5 * PITCH + 1.4;

  const text = $derived(String(value ?? '0'));

  const dots = $derived.by(() => {
    const out: { cx: number; cy: number }[] = [];
    for (let idx = 0; idx < text.length; idx++) {
      const ch = text[idx].toLowerCase();
      const rows = GLYPHS[ch] ?? GLYPHS[' '];
      const baseX = idx * CHAR_ADVANCE;
      for (let r = 0; r < 7; r++) {
        const mask = rows[r];
        for (let c = 0; c < 5; c++) {
          if (mask & (1 << (4 - c))) {
            out.push({
              cx: Number((baseX + c * PITCH + 0.5).toFixed(2)),
              cy: Number((r * PITCH + 0.5).toFixed(2)),
            });
          }
        }
      }
    }
    return out;
  });

  const vbWidth = $derived(Math.max(1, text.length * CHAR_ADVANCE - 1.4 + 0.2));
  const vbHeight = 7 * PITCH - 0.4;
  const svgWidth = $derived(Math.round((vbWidth / vbHeight) * height));
</script>

<span class="dot-matrix-wrap" class:has-degree={unit === '°'} style:color>
  <svg
    class="dot-matrix-svg"
    width={svgWidth}
    {height}
    viewBox={`0 0 ${vbWidth.toFixed(2)} ${vbHeight.toFixed(2)}`}
    fill="currentColor"
    aria-label={unit ? `${text} ${unit}` : text}
    role="img"
  >
    {#each dots as dot, i (i)}
      <circle cx={dot.cx} cy={dot.cy} r="0.44" />
    {/each}
  </svg>
  {#if unit === '°'}
    <span
      class="dot-matrix-degree"
      style:width={`${Math.max(8, Math.round(height * 0.34))}px`}
      style:height={`${Math.max(8, Math.round(height * 0.34))}px`}
      aria-hidden="true"
    ></span>
  {:else if unit}
    <span class="dot-matrix-unit" style:font-size={`${Math.max(12, Math.round(height * 0.46))}px`}>{unit}</span>
  {/if}
</span>

<style>
  .dot-matrix-wrap {
    display: inline-flex;
    align-items: baseline;
    gap: 6px;
    line-height: 1;
    vertical-align: middle;
  }

  .dot-matrix-wrap.has-degree {
    align-items: flex-start;
    gap: 5px;
  }

  .dot-matrix-svg {
    display: block;
    flex: none;
  }

  .dot-matrix-degree {
    display: inline-block;
    border-radius: 50%;
    border: 1.5px solid currentColor;
    opacity: 0.92;
    margin-top: 1px;
    flex: none;
  }

  .dot-matrix-unit {
    font-weight: 300;
    letter-spacing: 0.02em;
    opacity: 0.88;
    line-height: 1;
  }
</style>
