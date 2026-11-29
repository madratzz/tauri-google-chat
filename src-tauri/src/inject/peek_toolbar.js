(function() {
    if (window.top !== window || window.__gcdPeekToolbar) return;
    window.__gcdPeekToolbar = true;
    function inject() {
        var root = document.documentElement;
        if (document.getElementById('_peek_toolbar') || !root) return;
        var bar = document.createElement('div');
        bar.id = '_peek_toolbar';
        bar.setAttribute('role', 'toolbar');
        bar.style.cssText = 'position:fixed;bottom:0;left:0;right:0;height:44px;background:rgb(32,33,36);display:flex;align-items:center;justify-content:flex-end;padding:0 14px;gap:10px;z-index:2147483647;border-top:1px solid rgba(255,255,255,0.08);font-family:-apple-system,BlinkMacSystemFont,"Segoe UI",system-ui,sans-serif;box-sizing:border-box;';
        function button(label, title, bg, fg, action) {
            var b = document.createElement('button');
            b.textContent = label;
            b.title = title;
            b.style.cssText = 'background:' + bg + ';color:' + fg + ';border:none;padding:7px 16px;border-radius:20px;cursor:pointer;font-size:12px;font-weight:600;';
            b.onclick = function(e) { e.preventDefault(); window.location.href = 'https://peek-action.tauri.internal/' + action; };
            return b;
        }
        bar.appendChild(button('↗ Pop Out', 'Open in a separate window', '#8ab4f8', '#202124', 'expand'));
        bar.appendChild(button('✕ Close', 'Close (Esc)', 'rgba(255,255,255,0.12)', '#e8eaed', 'close'));
        // On <html>, not <body>: a transformed or hidden body would otherwise
        // capture or clip the fixed bar.
        root.appendChild(bar);
        if (document.body) document.body.style.paddingBottom = '44px';
    }
    window.addEventListener('keydown', function(e) {
        if (e.key === 'Escape') window.location.href = 'https://peek-action.tauri.internal/close';
    }, true);
    // Pages that rebuild their DOM can drop the bar; put it back.
    setInterval(inject, 1000);
    document.addEventListener('DOMContentLoaded', inject);
    window.addEventListener('load', inject);
    inject();
})();
