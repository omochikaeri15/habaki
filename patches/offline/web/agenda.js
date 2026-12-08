var WEEK = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'],
    NAMES = [
        'Cat Unit',
        'Evolution',
        'Cat Food',
        'Item',
        'XP',
        'Evolve Material',
        'Talent Orb',
        'Cat Ticket',
        'Event Ticket',
    ],
    OWNED = [' (Collect)', ' (Unlock)'],
    ROOMY = 0.84,
    high = null,
    KINDS = ['ctg00', 'ctg01', 'ctg02', 'ctg03', 'ctg04', 'ctg05', 'ctg06', 'ctg07', 'ctg08'],
    DAY = 86400,
    JAPAN = 54000,
    origin = 0,
    slots = [],
    groups = [],
    group = null;
function all(query, root) {
    return Array.prototype.slice.call((root || document).querySelectorAll(query));
}
function pick(day) {
    all('.cld_box01').forEach(function (box, i) {
        box.style.display = i == day ? 'block' : 'none';
    });
    all('.cld_menu01 li').forEach(function (tab, i) {
        tab.className = i == day ? 'current' : '';
    });
    fit();
}
function label(kind, got) {
    return NAMES[kind] + (got ? OWNED[kind] : '');
}
function raised(text, look) {
    if (high !== null) return high;
    high = 0;
    try {
        var ink = document.createElement('canvas').getContext('2d');
        ink.font = look.fontWeight + ' ' + look.fontSize + ' ' + look.fontFamily;
        var size = ink.measureText('H'),
            up = size.fontBoundingBoxAscent,
            down = size.fontBoundingBoxDescent,
            range = document.createRange();
        range.selectNodeContents(text);
        var line = range.getBoundingClientRect(),
            box = text.getBoundingClientRect();
        if (up > 0 && line.height > 0) {
            var rise =
                Math.abs(line.height - Math.round(up) - Math.round(down)) < 0.6
                    ? Math.round(up)
                    : (line.height * up) / (up + down);
            high = box.top + box.height / 2 - (line.top + rise - size.actualBoundingBoxAscent / 2);
        }
    } catch (error) {}
    return high;
}
function halves(name) {
    var best = null,
        at = name.indexOf(' ');
    while (at > 0) {
        var longer = Math.max(at, name.length - at - 1);
        if (!best || longer < best[2]) best = [name.slice(0, at), name.slice(at + 1), longer];
        at = name.indexOf(' ', at + 1);
    }
    return best;
}
function fit() {
    var ratio = window.devicePixelRatio || 1;
    all('.pill').forEach(function (pill) {
        var text = pill.firstChild,
            look = getComputedStyle(pill),
            room = pill.clientWidth - parseFloat(look.paddingLeft) - parseFloat(look.paddingRight);
        if (!(room > 0)) return;
        var name = label(pill.getAttribute('data-kind'), pill.className.indexOf('got') >= 0),
            cut = halves(name);
        pill.style.top = '';
        text.style.transform = '';
        text.className = '';
        text.innerHTML = name;
        var lift = raised(text, look),
            scale = Math.min(1, room / text.offsetWidth);
        if (scale < 1 && cut) {
            text.className = 'two';
            text.innerHTML = cut[0] + '<br>' + cut[1];
            var twice = Math.min(1, room / text.offsetWidth, (pill.clientHeight * ROOMY) / text.offsetHeight);
            if (twice >= scale) scale = twice;
            else {
                text.className = '';
                text.innerHTML = name;
            }
        }
        text.style.transform =
            'translateY(' +
            Math.round(lift * scale * ratio) / ratio +
            'px)' +
            (scale < 1 ? ' scale(' + scale + ')' : '');
        var edge = (pill.getBoundingClientRect().top + (window.pageYOffset || 0)) * ratio;
        pill.style.top = (Math.round(edge) - edge) / ratio + 'px';
    });
}
function icon(kind, got) {
    var picture = PICS[(got ? 'g' : 'c') + kind];
    return picture
        ? '<img src="' + picture + '" alt="">'
        : '<span class="pill k' +
              kind +
              (got ? ' got' : '') +
              '" data-kind="' +
              kind +
              '"><span>' +
              label(kind, got) +
              '</span></span>';
}
function setVisible(name, visible) {
    var list = document.getElementsByName(name);
    for (var i = 0; i < list.length; i++) list[i].style.display = visible ? 'inline-block' : 'none';
}
function setTime(time) {
    var now = new Date(time * 1000),
        tabs = document.getElementsByName('date_str'),
        boxes = all('.cld_box01');
    origin = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
    slots = [];
    groups = [];
    group = null;
    for (var day = 0; day < boxes.length; day++) {
        var date = new Date(origin + day * DAY * 1000),
            html =
                '<table class="table_day01"><tr><th class="tbl_area01 tht_time">Start Time</th><th class="tbl_area02"><table class="table_hour01"><tr><th class="category">Category</th><th class="event">Event</th><th class="level">Difficulty</th></tr></table></th></tr>';
        tabs[day].innerHTML =
            '<p>' + (date.getMonth() + 1) + '/' + date.getDate() + '（' + WEEK[date.getDay()] + '）</p>';
        slots[day] = [];
        for (var hour = 0; hour < 24; hour++) {
            slots[day][hour] = '';
            html +=
                '<tr><td class="hour"><p>' +
                hour +
                ':00～</p></td><td class="detail"><table class="table_dummy"><tr><td class="category">&nbsp;</td><td class="event"></td><td class="limit"></td><td class="level"></td></tr></table><table class="table_hour01 real"></table></td></tr>';
        }
        boxes[day].innerHTML = html + '</table>';
    }
    boxes[0].firstChild.rows[now.getHours() + 1].style.border = 'solid 2px #f00';
}
function period(from, to) {
    var length = to - from,
        hours = Math.floor(length / 3600),
        days = length / DAY;
    if (hours <= 24) return '(' + hours + ' hrs)<br>';
    if (days > 1 && days <= 31)
        return Math.round((from - JAPAN) % DAY == 0 && (to - JAPAN) % DAY == 0 ? days - 1 : days) + ' Day(s) Left';
    return '';
}
function setEventList(list) {
    for (var i = 0; i < list.length; i++) {
        var row = list[i],
            day = Math.floor((row[0] * 1000 - origin) / (DAY * 1000));
        if (day < 0 || day >= slots.length) continue;
        var kind = row[5],
            known = kind >= 0 && kind < KINDS.length,
            name = known ? KINDS[kind] : 'ctg_none',
            level = '-';
        if (row[9] == false) name += ' ctg_incomplete';
        if (row[6] > 0) level = '★' + row[6] + (row[6] == row[7] ? '' : '～' + row[7]);
        slots[day][new Date(row[0] * 1000).getHours()] +=
            '<tr class="' +
            name +
            '"><td class="category">' +
            (known ? icon(kind, kind < 2 && row[8] == true) : '-') +
            '</td><td class="event"><span class="color' +
            row[4] +
            '">' +
            row[3] +
            '</span></td><td class="limit">' +
            period(row[0], row[1]) +
            '</td><td class="level">' +
            level +
            '</td></tr>';
    }
}
function setCategory(name, color) {
    group = { name: name, color: color, maps: [] };
    for (var i = 0; i < groups.length; i++)
        if (groups[i].name == name) {
            groups[i] = group;
            return;
        }
    groups.push(group);
}
function setMap(id, name, checked) {
    if (group) group.maps.push({ id: id, name: name, checked: checked });
}
function updateTable() {
    all('.cld_box01').forEach(function (box, day) {
        all('.real', box).forEach(function (table, hour) {
            if (slots[day] && slots[day][hour]) table.innerHTML = slots[day][hour];
        });
    });
    var html = '',
        settings = document.getElementById('notification_settings');
    groups.forEach(function (listed) {
        html +=
            '<p class="ttl_chk"><span style="color:' + listed.color + '" class="fw">●' + listed.name + '</span></p>';
        listed.maps.forEach(function (map) {
            html +=
                '<span class="check"><label><input type="checkbox" value="' +
                map.id +
                '"' +
                (map.checked ? ' checked' : '') +
                '>' +
                map.name +
                '</label></span>';
        });
    });
    settings.innerHTML = html;
    fit();
    all('input', settings).forEach(function (box) {
        box.onchange = function () {
            location.href = 'ponos-api://notification/?id=' + box.value + '&value=' + (box.checked ? 1 : 0);
        };
    });
    filter();
}
function setFilter(labels) {
    for (var kind = 0; kind < NAMES.length && kind + 2 < labels.length; kind++) NAMES[kind] = labels[kind + 2];
    all('.pill').forEach(function (pill) {
        pill.firstChild.innerHTML = label(pill.getAttribute('data-kind'), pill.className.indexOf('got') >= 0);
    });
    fit();
    var order = labels.slice(2).concat([labels[1], labels[0]]);
    all('.filter_check label').forEach(function (label, i) {
        var box = label.firstChild;
        label.innerHTML = '';
        label.appendChild(box);
        if (i < order.length) label.insertAdjacentHTML('beforeend', order[i]);
    });
}
function filter() {
    var kinds = [],
        incomplete = false;
    all('.filter_check input').forEach(function (box) {
        if (!box.checked) return;
        if (box.value == 'ctg_incomplete') incomplete = true;
        else kinds.push(box.value);
    });
    all('.real tr').forEach(function (row) {
        var names = row.className.split(' '),
            shown = kinds.length == 0;
        for (var i = 0; i < kinds.length; i++) if (names.indexOf(kinds[i]) >= 0) shown = true;
        if (incomplete && names.indexOf('ctg_incomplete') < 0) shown = false;
        row.style.display = shown ? '' : 'none';
    });
}
all('.cld_menu01 li').forEach(function (tab, day) {
    tab.onclick = function () {
        pick(day);
    };
});
all('.filter_check input').forEach(function (box) {
    box.onchange = filter;
});
window.onresize = fit;
pick(0);
