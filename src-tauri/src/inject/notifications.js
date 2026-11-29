// Replaces window.Notification so Google Chat's per-message notifications
// reach the desktop. WebKitGTK denies the permission, WKWebView has no
// Notification API, and WebView2 drops them unless the host handles them.
// Adapted from ankurk91/google-chat-tauri (GPL-3.0-only).
(function () {
  if (window.top !== window || window.__gcdNotifications) return;
  if (location.origin !== 'https://chat.google.com') return;
  window.__gcdNotifications = true;

  const ignore = () => {};
  const MAX_LIVE = 50;
  const live = new Map();
  let seq = 0;

  function invoke(command, args) {
    const ipc = window.__TAURI_INTERNALS__;
    if (!ipc || !ipc.invoke) return Promise.reject(new Error('tauri ipc not ready'));
    return ipc.invoke(command, args || {});
  }

  class GcdNotification {
    constructor(title, options) {
      options = options || {};
      this._id = ++seq;
      this._listeners = { click: [], close: [], show: [], error: [] };
      this.title = String(title);
      this.body = options.body || '';
      this.icon = options.icon || '';
      this.tag = options.tag || '';
      this.data = options.data;
      this.onclick = this.onclose = this.onshow = this.onerror = null;

      live.set(this._id, this);
      live.delete(this._id - MAX_LIVE);

      invoke('show_notification', {
        id: this._id,
        title: this.title,
        body: options.body || null,
      }).catch((e) => console.error('[gcd] show_notification failed:', e));
    }

    addEventListener(type, handler) {
      if (this._listeners[type] && typeof handler === 'function') this._listeners[type].push(handler);
    }

    removeEventListener(type, handler) {
      const list = this._listeners[type];
      const at = list ? list.indexOf(handler) : -1;
      if (at !== -1) list.splice(at, 1);
    }

    close() {
      live.delete(this._id);
      this._dispatch('close');
    }

    _dispatch(type) {
      const event = { type, target: this, currentTarget: this, preventDefault: ignore, stopPropagation: ignore };
      const handlers = [];
      if (typeof this['on' + type] === 'function') handlers.push(this['on' + type]);
      handlers.push(...this._listeners[type]);
      for (const h of handlers) {
        try { h.call(this, event); } catch (e) { console.error('[gcd] notification handler threw:', e); }
      }
      return handlers.length;
    }

    static requestPermission(callback) {
      if (typeof callback === 'function') callback('granted');
      return Promise.resolve('granted');
    }
  }
  GcdNotification.permission = 'granted';
  GcdNotification.maxActions = 0;

  window.Notification = GcdNotification;
  const reg = window.ServiceWorkerRegistration;
  if (reg && reg.prototype.showNotification) {
    reg.prototype.showNotification = function (title, options) {
      new GcdNotification(title, options);
      return Promise.resolve();
    };
    reg.prototype.getNotifications = () => Promise.resolve([]);
  }

  // Called by Rust (after raising the window) when a desktop notification is
  // clicked: run Chat's own click handler so it opens the conversation.
  window.__gcdNotificationClicked = function (id) {
    const n = live.get(id);
    if (n) n._dispatch('click');
  };
})();
