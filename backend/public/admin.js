document.addEventListener('click', (event) => {
  if (!(event.target instanceof Element)) return;

  const toggle = event.target.closest('[data-sidebar-toggle]');
  if (!toggle) return;

  const sidebar = document.querySelector('#admin-sidebar');
  if (!sidebar) return;

  const open = sidebar.classList.toggle('hidden') === false;
  sidebar.classList.toggle('flex', open);
  toggle.setAttribute('aria-expanded', String(open));
  toggle.setAttribute('aria-label', open ? 'Close navigation' : 'Open navigation');
});

document.addEventListener('submit', (event) => {
  if (!(event.target instanceof Element)) return;

  const form = event.target.closest('form[data-confirm]');
  if (form && !window.confirm(form.dataset.confirm)) {
    event.preventDefault();
    event.stopPropagation();
  }
}, true);
