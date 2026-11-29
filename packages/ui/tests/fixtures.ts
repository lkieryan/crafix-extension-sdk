export function bootstrap() {
  return {
    protocol_version: 2,
    page_id: 'page-a', package_digest: 'a'.repeat(64),
    environment: {
      revision: 1, color_scheme: 'light', theme: { background: '#ffffff', foreground: '#111111' },
      typography: { font_family: 'system-ui', monospace_family: 'monospace', font_size: 14, line_height: 20, resources: [] },
      locale: 'en', direction: 'ltr', text_scale: 1, reduced_motion: false,
      viewport: { width: 800, height: 600, insets: { top: 0, right: 0, bottom: 0, left: 0 } },
      native_catalog: { abi_version: 1, platform: "headless", components: {} },
    },
    configuration: { sequence: 1, revision: 'rev-1', mode: 'edit', display_name: 'Source', enabled: true, public_config: {}, account_label: null, can_reuse_saved_credential: false, phase: { kind: 'editing' } },
  };
}
