(function() {
    if (window.top !== window) return;
    function show() {
        if (document.getElementById('_gcd_offline') || !document.body) return;
        var b = document.createElement('div');
        b.id = '_gcd_offline';
        b.setAttribute('role', 'alert');
        b.style.cssText = 'position:fixed;top:12px;left:50%;transform:translateX(-50%);z-index:2147483647;background:#202124;color:#e8eaed;padding:10px 16px;border-radius:8px;font:13px system-ui,sans-serif;box-shadow:0 2px 8px rgba(0,0,0,.4);display:flex;gap:12px;align-items:center;';
        b.textContent = 'You are offline. Messages will sync when you reconnect.';
        var r = document.createElement('button');
        r.textContent = 'Retry';
        r.style.cssText = 'background:#8ab4f8;color:#202124;border:none;border-radius:14px;padding:4px 12px;cursor:pointer;font-weight:600;';
        r.onclick = function() { location.reload(); };
        b.appendChild(r);
        document.body.appendChild(b);
    }
    window.addEventListener('offline', show);
    window.addEventListener('online', function() {
        if (document.getElementById('_gcd_offline')) location.reload();
    });
    document.addEventListener('DOMContentLoaded', function() { if (!navigator.onLine) show(); });
})();
