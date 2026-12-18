export type AccentId = 'sage' | 'cobalt' | 'amber' | 'fig' | 'teal' | 'titanium';

export interface AccentThemeConfig {
  id: AccentId;
  label: string;
  swatch: string;
  brand: string;
  accentDark: string;
  accentLight: string;
  pillLight0: readonly [number, number, number];
  pillLight1: readonly [number, number, number];
  pillRimL: readonly [number, number, number];
  pillRimD: readonly [number, number, number];
  toggleTopL: readonly [number, number, number];
  toggleBotL: readonly [number, number, number];
  toggleTopD: readonly [number, number, number];
  toggleBotD: readonly [number, number, number];
}

export const ACCENT_THEMES: readonly AccentThemeConfig[] = [
  {
    id: 'sage',
    label: 'quiet sage',
    swatch: '#4E856B',
    brand: '#4E856B',
    accentDark: '#74B093',
    accentLight: '#34614B',
    pillLight0: [0.180, 0.345, 0.267],
    pillLight1: [0.345, 0.565, 0.459],
    pillRimL: [0.525, 0.780, 0.667],
    pillRimD: [0.455, 0.690, 0.576],
    toggleTopL: [0.455, 0.690, 0.576],
    toggleBotL: [0.204, 0.380, 0.294],
    toggleTopD: [0.306, 0.522, 0.420],
    toggleBotD: [0.157, 0.278, 0.220],
  },
  {
    id: 'cobalt',
    label: 'dusk cobalt',
    swatch: '#4C72A4',
    brand: '#4C72A4',
    accentDark: '#82A8DA',
    accentLight: '#34527A',
    pillLight0: [0.184, 0.286, 0.435],
    pillLight1: [0.341, 0.502, 0.706],
    pillRimL: [0.580, 0.722, 0.910],
    pillRimD: [0.510, 0.659, 0.855],
    toggleTopL: [0.510, 0.659, 0.855],
    toggleBotL: [0.204, 0.322, 0.478],
    toggleTopD: [0.298, 0.447, 0.643],
    toggleBotD: [0.153, 0.239, 0.361],
  },
  {
    id: 'amber',
    label: 'burnt clay',
    swatch: '#AD6747',
    brand: '#AD6747',
    accentDark: '#DB9674',
    accentLight: '#82472C',
    pillLight0: [0.443, 0.243, 0.153],
    pillLight1: [0.737, 0.467, 0.337],
    pillRimL: [0.906, 0.671, 0.549],
    pillRimD: [0.859, 0.588, 0.455],
    toggleTopL: [0.859, 0.588, 0.455],
    toggleBotL: [0.510, 0.278, 0.173],
    toggleTopD: [0.678, 0.404, 0.278],
    toggleBotD: [0.369, 0.204, 0.133],
  },
  {
    id: 'fig',
    label: 'smoked fig',
    swatch: '#875A75',
    brand: '#875A75',
    accentDark: '#BC8EA9',
    accentLight: '#643E55',
    pillLight0: [0.345, 0.212, 0.294],
    pillLight1: [0.604, 0.420, 0.533],
    pillRimL: [0.800, 0.635, 0.733],
    pillRimD: [0.737, 0.557, 0.663],
    toggleTopL: [0.737, 0.557, 0.663],
    toggleBotL: [0.392, 0.243, 0.333],
    toggleTopD: [0.529, 0.353, 0.459],
    toggleBotD: [0.286, 0.180, 0.247],
  },
  {
    id: 'teal',
    label: 'petrol teal',
    swatch: '#3D7F87',
    brand: '#3D7F87',
    accentDark: '#6DB7BF',
    accentLight: '#275D63',
    pillLight0: [0.137, 0.314, 0.337],
    pillLight1: [0.294, 0.565, 0.596],
    pillRimL: [0.518, 0.792, 0.820],
    pillRimD: [0.427, 0.718, 0.749],
    toggleTopL: [0.427, 0.718, 0.749],
    toggleBotL: [0.153, 0.365, 0.388],
    toggleTopD: [0.239, 0.498, 0.529],
    toggleBotD: [0.122, 0.278, 0.298],
  },
  {
    id: 'titanium',
    label: 'raw titanium',
    swatch: '#68706C',
    brand: '#68706C',
    accentDark: '#C8D0CC',
    accentLight: '#2B302E',
    pillLight0: [0.169, 0.188, 0.180],
    pillLight1: [0.353, 0.384, 0.369],
    pillRimL: [0.560, 0.596, 0.576],
    pillRimD: [0.784, 0.816, 0.800],
    toggleTopL: [0.560, 0.596, 0.576],
    toggleBotL: [0.169, 0.188, 0.180],
    toggleTopD: [0.408, 0.439, 0.424],
    toggleBotD: [0.227, 0.251, 0.239],
  },
];

function readSavedAccent(): AccentId {
  if (typeof localStorage === 'undefined') return 'sage';
  const saved = localStorage.getItem('mote-accent');
  return ACCENT_THEMES.some((a) => a.id === saved) ? (saved as AccentId) : 'sage';
}

class ThemeStore {
  themeMode = $state<'dark' | 'light'>(
    typeof localStorage !== 'undefined' && localStorage.getItem('mote-theme') === 'light' ? 'light' : 'dark'
  );
  accent = $state<AccentId>(readSavedAccent());
  accentConfig = $derived(ACCENT_THEMES.find((a) => a.id === this.accent) ?? ACCENT_THEMES[0]);
  accentPrimary = $derived(this.themeMode === 'light' ? this.accentConfig.accentLight : this.accentConfig.accentDark);
  hapticsEnabled = $state(typeof localStorage !== 'undefined' ? localStorage.getItem('mote-haptics') !== 'false' : true);
  userReducedMotion = $state(typeof localStorage !== 'undefined' ? localStorage.getItem('mote-reduced-motion') === 'true' : false);
  systemReducedMotion = $state(typeof window !== 'undefined' ? window.matchMedia('(prefers-reduced-motion: reduce)').matches : false);
  motionReduced = $derived(this.userReducedMotion || this.systemReducedMotion);

  onboardingOpen = $state(typeof localStorage !== 'undefined' && localStorage.getItem('mote-onboarded') !== 'true');
  onboardingScanDone = $state(false);
  onboardingError = $state('');
  documentHidden = $state(typeof document !== 'undefined' ? document.hidden : false);

  private themeApplyStarted = false;
  private themeSwitchRaf1 = 0;
  private themeSwitchRaf2 = 0;

  syncRootTheme = () => {
    if (typeof document === 'undefined') return;
    const mode = this.themeMode;
    const accentId = this.accent;
    const root = document.documentElement;
    if (this.themeApplyStarted) {
      if (this.themeSwitchRaf1) window.cancelAnimationFrame(this.themeSwitchRaf1);
      if (this.themeSwitchRaf2) window.cancelAnimationFrame(this.themeSwitchRaf2);
      // Suppress CSS color/border transitions until the new theme frame has actually painted
      root.dataset.themeSwitching = '1';
      this.themeSwitchRaf1 = window.requestAnimationFrame(() => {
        this.themeSwitchRaf1 = 0;
        this.themeSwitchRaf2 = window.requestAnimationFrame(() => {
          this.themeSwitchRaf2 = 0;
          delete root.dataset.themeSwitching;
        });
      });
    } else {
      this.themeApplyStarted = true;
    }
    root.dataset.theme = mode;
    root.dataset.accent = accentId;
    const metaTheme = document.querySelector<HTMLMetaElement>('meta[name="theme-color"]');
    if (metaTheme) metaTheme.content = mode === 'light' ? '#F3F5F3' : '#0B0D0C';
  };

  setAccent = (next: AccentId) => {
    if (this.accent === next) return;
    this.accent = next;
    queueMicrotask(() => {
      try { localStorage.setItem('mote-accent', next); } catch {}
    });
    this.triggerHaptic(10);
  };

  syncReducedMotionClass = () => {
    if (typeof document === 'undefined') return;
    document.documentElement.classList.toggle('reduce-motion', this.userReducedMotion);
    document.body.classList.toggle('reduce-motion', this.userReducedMotion);
  };

  triggerHaptic = (duration = 12) => {
    if (!this.hapticsEnabled) return;
    try { navigator.vibrate?.(duration); } catch {}
  };

  setThemeMode = (next: 'dark' | 'light') => {
    if (this.themeMode === next) return;
    this.themeMode = next;
    queueMicrotask(() => {
      try { localStorage.setItem('mote-theme', next); } catch {}
    });
    this.triggerHaptic(10);
  };

  toggleThemeMode = () => {
    this.setThemeMode(this.themeMode === 'dark' ? 'light' : 'dark');
  };

  toggleHaptics = () => {
    this.hapticsEnabled = !this.hapticsEnabled;
    try { localStorage.setItem('mote-haptics', String(this.hapticsEnabled)); } catch {}
    if (this.hapticsEnabled) this.triggerHaptic(15);
  };

  toggleReducedMotion = () => {
    this.userReducedMotion = !this.userReducedMotion;
    try { localStorage.setItem('mote-reduced-motion', String(this.userReducedMotion)); } catch {}
  };

  dismissOnboarding = () => {
    this.onboardingOpen = false;
    try { localStorage.setItem('mote-onboarded', 'true'); } catch {}
  };

  cleanup = () => {
    if (this.themeSwitchRaf1) window.cancelAnimationFrame(this.themeSwitchRaf1);
    if (this.themeSwitchRaf2) window.cancelAnimationFrame(this.themeSwitchRaf2);
    this.themeSwitchRaf1 = 0;
    this.themeSwitchRaf2 = 0;
  };
}

export const theme = new ThemeStore();
