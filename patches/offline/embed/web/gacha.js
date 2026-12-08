function setProbability(list) {
    var e = document.getElementById('probability');
    if (!e || list.length != 5) return;
    var rows = [
        ['rate01', 'Uber Super Rare', list[3]],
        ['rate02', 'Super Rare', list[2]],
        ['rate03', 'Rare', list[1]],
    ];
    if (list[4] > 0) rows.push(['rate04', '??? Rare', list[4]]);
    var s = '<table class="rate_box"><tr class="rate_ttl"><th colspan="2"><p>Drop rate by rarity</p></th></tr>';
    for (var i = 0; i < rows.length; i++)
        s +=
            '<tr class="' +
            rows[i][0] +
            '"><td class="rate_txt01"><p>' +
            rows[i][1] +
            '</p></td><td><p>' +
            rows[i][2] / 100 +
            '％</p></td></tr>';
    e.innerHTML = s + '</table>';
}
