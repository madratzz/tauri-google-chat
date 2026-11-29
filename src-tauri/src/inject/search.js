// Ctrl/Cmd+F focuses Google Chat's own search box. Chat collapses the box
// behind a button, so open it first and wait for the input to appear.
(function () {
  if (window.top !== window || window.__gcdSearch) return;
  if (location.origin !== 'https://chat.google.com') return;
  window.__gcdSearch = true;

  function findInput() {
    return document.querySelector('[role="search"] input, input[aria-label*="Search" i]');
  }

  window.__gcdFocusSearch = function () {
    let input = findInput();
    if (input) { input.focus(); input.select && input.select(); return; }
    const button = document.querySelector('[role="search"] button, [role="search"] [role="button"]');
    if (button) button.click();
    let tries = 0;
    const timer = setInterval(function () {
      input = findInput();
      if (input || ++tries > 20) {
        clearInterval(timer);
        if (input) input.focus();
      }
    }, 50);
  };
})();
