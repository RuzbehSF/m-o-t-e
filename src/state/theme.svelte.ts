class ThemeStore {
  themeMode = $state<'dark' | 'light'>(
    typeof localStorage !== 'undefined' && localStorage.getItem('mote-theme') === 'light' ? 'light' : 'dark'
  );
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
    const root = document.documentElement;
    if (this.themeApplyStarted) {
      if (this.themeSwitchRaf1) window.cancelAnimationFrame(this.themeSwitchRaf1);
      if (this.themeSwitchRaf2) window.cancelAnimationFrame(this.themeSwitchRaf2);
      // Suppress 120-250ms CSS color/border transitions across DOM nodes during root theme flip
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
    const metaTheme = document.querySelector<HTMLMetaElement>('meta[name="theme-color"]');
    if (metaTheme) metaTheme.content = mode === 'light' ? '#F2F4F8' : '#06070A';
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
