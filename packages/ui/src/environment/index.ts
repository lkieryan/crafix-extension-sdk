import { effect, setColorScheme, setTheme, signal, type Accessor, type Theme } from 'nsh';
import type { PageEnvironment } from '../configuration';

export type { PageEnvironment };

export function bindPageEnvironment(environment: Accessor<PageEnvironment>, base?: Theme): Accessor<Error | null> {
  const error = signal<Error | null>(null);
  let previous = '';
  effect(() => {
    const value = environment();
    const tokens = { ...value.theme, 'font-sans': value.typography.font_family, 'font-mono': value.typography.monospace_family };
    const signature = JSON.stringify([tokens, value.color_scheme]);
    if (previous === signature) return;
    try {
      setTheme({ ...base, cssVars: { ...base?.cssVars, light: { ...base?.cssVars?.light, ...tokens }, dark: { ...base?.cssVars?.dark, ...tokens } } });
      setColorScheme(value.color_scheme);
      previous = signature;
      error.set(null);
    } catch (cause) {
      error.set(cause instanceof Error ? cause : new Error('Invalid host theme'));
    }
  });
  return error;
}
