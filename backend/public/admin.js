document.addEventListener('click', (event) => {
  if (!(event.target instanceof Element)) return;

  const toggle = event.target.closest('[data-sidebar-toggle]');
  if (toggle) {
    const sidebar = document.querySelector('#admin-sidebar');
    if (sidebar) {
      const open = sidebar.classList.toggle('hidden') === false;
      sidebar.classList.toggle('flex', open);
      toggle.setAttribute('aria-expanded', String(open));
      toggle.setAttribute('aria-label', open ? 'Close navigation' : 'Open navigation');
    }
    return;
  }

  const add = event.target.closest('[data-add-global-item]');
  if (add) {
    const section = add.closest('[data-global-repeater]');
    const template = section?.querySelector('[data-global-repeater-template]');
    const list = section?.querySelector('[data-global-repeater-list]');
    if (template && list) {
      const rows = [...document.querySelectorAll('[data-global-repeater-item]')];
      const nextIndex = rows.reduce((maximum, row) => Math.max(maximum, Number(row.dataset.itemIndex) + 1), 0);
      list.insertAdjacentHTML('beforeend', template.innerHTML.replaceAll('__INDEX__', String(nextIndex)));
      reindexGlobalItems();
    }
    return;
  }

  const remove = event.target.closest('[data-remove-global-item]');
  if (remove) {
    remove.closest('[data-global-repeater-item]')?.remove();
    reindexGlobalItems();
    return;
  }

  const move = event.target.closest('[data-move-global-item]');
  if (move) {
    const row = move.closest('[data-global-repeater-item]');
    const list = row?.parentElement;
    if (row && list) {
      if (move.dataset.moveGlobalItem === 'up' && row.previousElementSibling) {
        list.insertBefore(row, row.previousElementSibling);
      } else if (move.dataset.moveGlobalItem === 'down' && row.nextElementSibling) {
        list.insertBefore(row.nextElementSibling, row);
      }
      reindexGlobalItems();
    }
  }
});

document.addEventListener('submit', (event) => {
  if (!(event.target instanceof HTMLFormElement)) return;
  const form = event.target;
  const confirmation = form.dataset.confirm || event.submitter?.dataset.confirm;
  if (confirmation && !window.confirm(confirmation)) {
    event.preventDefault();
    event.stopPropagation();
    return;
  }
  if (form.matches('[data-global-content-form]')) reindexGlobalItems();
}, true);

function reindexGlobalItems() {
  const rows = [...document.querySelectorAll('[data-global-repeater-item]')];
  rows.forEach((row, index) => {
    row.dataset.itemIndex = String(index);
    row.querySelectorAll('[name]').forEach((input) => {
      input.name = input.name.replace(/^items\[(?:\d+|__INDEX__)\]/, `items[${index}]`);
    });
  });
}
