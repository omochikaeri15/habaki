function setCurrentStageIndex(index) {
    for (var i = 0; i <= index; i++) {
        var e = document.getElementById('stage' + i + '_block');
        if (e != undefined) {
            e.style.display = 'block';
        }
    }
    if (index >= 100) {
        var s = document.getElementById('level_star');
        if (s != undefined) {
            var str = '';
            for (var i = 0; i < STARS; i++) {
                str += i < parseInt(index / 100) ? '<span class="star on">★</span>' : '<span class="star off">☆</span>';
            }
            s.innerHTML = str;
        }
    }
}
function setData(key, value) {
    var k = document.getElementById(key + '_key');
    var v = document.getElementById(key + '_value');
    if (k != undefined && v != undefined) {
        k.style.display = 'inline';
        v.style.display = 'inline';
        v.innerHTML = value;
    }
}
function enableData(id) {
    var e = document.getElementById(id);
    if (e != undefined) {
        e.style.display = '';
    }
}
