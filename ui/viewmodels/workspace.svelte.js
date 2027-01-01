import { backendMessage, t } from '../i18n.svelte.js';
import { winox } from '../model/winox.js';

export class Workspace {
  configuration = $state({ drives: [], modules: [] });
  phase = $state('loading');
  detail = $state('');
  status = $derived(this.detail ? backendMessage(this.detail) : t(this.phase));
  ready = $state(false);
  pending = $state(false);
  failed = $state(false);
  busy = $derived(!this.ready || this.pending);

  mount(onReady) {
    let disposed = false;
    let unlisten;

    const start = async () => {
      try {
        const unsubscribe = await winox.listenProgress((status) => {
          this.detail = status;
        });
        if (disposed) {
          unsubscribe();
          return;
        }
        unlisten = unsubscribe;

        const configuration = await winox.initialize();
        if (disposed) return;
        this.configuration = configuration;
        this.ready = true;
        this.detail = '';
        this.phase = 'ready';
        onReady(configuration);
      } catch (error) {
        if (!disposed) this.showError(error);
      }
    };

    void start();
    return () => {
      disposed = true;
      unlisten?.();
    };
  }

  showError(error) {
    this.failed = true;
    this.detail = error instanceof Error ? error.message : String(error);
  }

  async run(action, apply) {
    if (this.busy) return false;

    this.pending = true;
    this.failed = false;
    this.detail = '';
    this.phase = 'preparing';
    try {
      apply(await winox.execute(action));
      this.detail = '';
      this.phase = 'ready';
      return true;
    } catch (error) {
      this.showError(error);
      return false;
    } finally {
      this.pending = false;
    }
  }
}
