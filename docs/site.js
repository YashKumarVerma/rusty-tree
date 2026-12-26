// Small extras. Every page is readable without this file.
const KEY = "rusty-tree-done";

function load() {
  try { return new Set(JSON.parse(localStorage.getItem(KEY)) || []); } catch { return new Set(); }
}

const done = load();

function paint() {
  for (const link of document.querySelectorAll("[data-page]")) {
    link.classList.toggle("is-done", done.has(link.dataset.page));
  }
}

const box = document.querySelector("[data-done]");
if (box) {
  box.checked = done.has(box.dataset.done);
  box.addEventListener("change", () => {
    if (box.checked) done.add(box.dataset.done); else done.delete(box.dataset.done);
    try { localStorage.setItem(KEY, JSON.stringify([...done])); } catch { /* private mode */ }
    paint();
  });
}
paint();

// The lesson list starts closed on small screens, and is always open on large ones.
const menu = document.querySelector(".menu");
const small = matchMedia("(max-width: 60rem)");
const sync = () => { menu.open = !small.matches; };
small.addEventListener("change", sync);
sync();
