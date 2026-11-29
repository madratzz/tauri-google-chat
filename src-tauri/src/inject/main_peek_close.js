(function() {
    if (window.top !== window) return;
    function close(e) {
        if (!window.__gcdPeekOpen) return;
        window.__gcdPeekOpen = false;
        if (e) { e.preventDefault(); e.stopPropagation(); }
        window.location.href = 'https://peek-action.tauri.internal/close';
    }
    document.addEventListener('keydown', function(e) { if (e.key === 'Escape') close(e); }, true);
    document.addEventListener('mousedown', close, true);
})();
