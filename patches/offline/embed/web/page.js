function setIcons(m) {
    var l = document.querySelectorAll('[data-icon]');
    for (var i = 0; i < l.length; i++) {
        var e = l[i],
            d = m[e.getAttribute('data-icon')];
        if (d) {
            if (e.tagName == 'IMG') e.src = d;
            else e.style.backgroundImage = 'url(' + d + ')';
            e.removeAttribute('data-icon');
        }
    }
}
