(function() {
    function multi(el) {
        if (el && el.tagName === 'INPUT' && el.type === 'file' && !el.multiple && !el.hasAttribute('capture')) {
            el.multiple = true;
        }
    }
    var click = HTMLInputElement.prototype.click;
    HTMLInputElement.prototype.click = function() { multi(this); return click.apply(this, arguments); };
    var showPicker = HTMLInputElement.prototype.showPicker;
    if (showPicker) {
        HTMLInputElement.prototype.showPicker = function() { multi(this); return showPicker.apply(this, arguments); };
    }
    document.addEventListener('click', function(e) { multi(e.target); }, true);
})();
