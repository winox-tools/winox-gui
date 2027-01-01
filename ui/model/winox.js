import { t } from '../i18n.svelte.js';
function tauri() {
  const bridge = window.__TAURI__;
  if (!bridge) {
    throw new Error(t('openInWinox'));
  }
  return bridge;
}

export const winox = {
  initialize() {
    return tauri().core.invoke('initialize');
  },

  execute(action) {
    return tauri().core.invoke('execute', { action });
  },

  applicationIcons() {
    return tauri().core.invoke('application_icons');
  },

  applicationSizes(refresh) {
    return tauri().core.invoke('application_sizes', { refresh });
  },

  listenProgress(update) {
    return tauri().event.listen('work-progress', ({ payload }) =>
      update(payload),
    );
  },
};
