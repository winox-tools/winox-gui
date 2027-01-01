export class Dialogs {
  current = $state(null);
  #resolve;

  show(content) {
    this.current = content;
  }

  close(accepted = false) {
    const resolve = this.#resolve;
    this.#resolve = undefined;
    this.current = null;
    resolve?.(accepted);
  }

  ask(title, text, label, values) {
    this.show({ kind: 'confirm', title, text, label, values });
    return new Promise((resolve) => {
      this.#resolve = resolve;
    });
  }
}
