import { winox } from '../model/winox.js';

export class Workspace {
  page = $state('disk');
  configuration = $state({ drives: [], modules: [] });
  status = $state('Загрузка…');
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
          this.status = status;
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
        this.status = 'Готово';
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
    this.status = error instanceof Error ? error.message : String(error);
  }

  async run(action, apply) {
    if (this.busy) return false;

    this.pending = true;
    this.failed = false;
    this.status = 'Подготовка…';
    try {
      apply(await winox.execute(action));
      this.status = 'Готово';
      return true;
    } catch (error) {
      this.showError(error);
      return false;
    } finally {
      this.pending = false;
    }
  }

  async removeModule(module, dialogs) {
    if (
      await dialogs.ask(
        'Удалить модуль',
        'Удалить установленную копию ' + module.id + '?',
        'Удалить',
      )
    ) {
      await this.run({ action: 'remove_module', id: module.id }, (data) => {
        this.configuration = data;
      });
      if (this.failed) return;
    }
    dialogs.show({ kind: 'modules', title: 'Модули' });
  }
}
