// Meldet die Höhe des Beispiels an den Rahmen der Vorschau. Der Rahmen hat keine Herkunft (Sandbox
// ohne allow-same-origin), darum `*`; die Nachricht trägt nur eine Zahl.
(function () {
  function send() {
    var height = Math.ceil(document.body.getBoundingClientRect().height);
    parent.postMessage({ type: 'ui-beispiel-hoehe', hoehe: height }, '*');
  }
  window.addEventListener('load', send);
  if (typeof ResizeObserver === 'function') {
    new ResizeObserver(send).observe(document.body);
  }
  send();
})();
