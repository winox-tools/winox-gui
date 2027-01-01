<script>
  let { page, onNavigate, onModules } = $props();
</script>

<header class="navigation">
  <strong class="brand">winox</strong>
  <nav aria-label="Разделы">
    <button
      onclick={() => onNavigate('disk')}
      aria-current={page === 'disk' ? 'page' : undefined}
    >
      Диски
    </button>
    <button
      onclick={() => onNavigate('apps')}
      aria-current={page === 'apps' ? 'page' : undefined}
    >
      Приложения
    </button>
  </nav>
  <button class="quiet" onclick={onModules}>Модули</button>
</header>

<style>
  .navigation {
    display: flex;
    padding: 0 16px;
    gap: 20px;
    align-items: center;
    border-bottom: 1px solid var(--line);
    background: #202020;
  }

  .brand {
    font-size: 22px;
    font-weight: 700;
    letter-spacing: -0.05em;
  }

  nav {
    display: flex;
    align-self: stretch;
    margin-right: auto;
  }

  nav button {
    background: transparent;
    border: 0;
    border-radius: 0;
    padding: 0 15px;
    border-bottom: 2px solid transparent;
    color: var(--muted);
  }

  nav button[aria-current] {
    border-bottom-color: var(--accent);
    color: #fff;
  }

</style>
