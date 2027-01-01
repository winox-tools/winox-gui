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
    return this.askFor({ kind: 'confirm', title, text, label, values });
  }

  askText(title, value) {
    return this.askFor({ kind: 'text', title, value });
  }

  askFor(content) {
    this.show(content);
    return new Promise((resolve) => {
      this.#resolve = resolve;
    });
  }
}
