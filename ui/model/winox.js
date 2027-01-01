import { getLanguage, t } from '../i18n.svelte.js';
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
    if (action.action === 'disk_file') {
      const { operation, path, name } = action;
      return tauri().core.invoke('disk_file_action', { action: operation, path, name });
    }
    return tauri().core.invoke('execute', { action });
  },

  fileMenu(path) {
    return tauri().core.invoke('show_file_context_menu', { path, language: getLanguage() });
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
