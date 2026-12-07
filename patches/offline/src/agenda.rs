use std::fmt::Write as _;

use super::page::{self, Icons, Page, Picture};

const PAGES: &str = "https://ponosgames.com/information/appli/battlecats/calendar/";
const FILE: &str = "index_auto_2.html";
const DAYS: usize = 7;
const KINDS: usize = 9;
const OWNABLE: usize = 2;
const PICTURED: [(&str, &str); 2] = [("c", ""), ("g", "_get")];
const HEAD: &str = "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0, maximum-scale=1.0, user-scalable=0\">";
const STYLE: &str = "html,body{-webkit-text-size-adjust:none;height:100%}body,div,ul,li,h3,p,table,th,td{margin:0;padding:0}article{display:block;text-align:center;margin:0 auto;min-height:100%;max-width:640px}table{border-collapse:collapse;border-spacing:0;font-size:1em}table th{font-weight:normal;vertical-align:top}ul{list-style:none}body{font-family:sans-serif;line-height:1.8;font-size:13px;text-align:center;background-color:#f2eeba;background-image:linear-gradient(#e5d18f 1px,transparent 1px),linear-gradient(90deg,#e5d18f 1px,transparent 1px);background-size:25px 25px}span.fs76{font-size:76%}span.fw{font-weight:bold}#wrapper{min-width:320px;overflow:hidden}#event h3{font-size:110%;font-weight:bold;color:#fff;text-align:center;text-shadow:0 -1px 1px rgba(0,0,0,.2),0 1px 1px rgba(0,0,0,.1);padding:4px 0;background:linear-gradient(to bottom,#666 0%,#000 75%)}#event .content{text-align:left;background:#fff599}#event .content .block{padding:10px}.cld_menu01{max-width:500px;margin:0 auto}.cld_menu01 ul{width:100%;overflow:hidden}.cld_menu01 ul li{width:25%;float:left}.cld_menu01 ul li p{border-radius:6px;padding:5px;margin:2px;border:solid 1px #fff;text-align:center;font-weight:bold;color:#555;cursor:pointer;background:linear-gradient(to bottom,#fefefe 55%,#ebebeb 100%);box-shadow:2px 2px 0 rgba(0,0,0,.05)}.cld_menu01 ul li.current p{background:#0cf;color:#fff;font-weight:bold}.cld_box01{display:none;width:100%;margin:0 auto;padding:5px 0 0 0}.cld_box01 .table_day01{width:100%;background-color:#fff}.cld_box01 table{border-collapse:collapse;line-height:1.4}.table_day01 .hour{border:solid 1px #ccc}.table_day01 .detail{border:solid 1px #ccc;border-left:none;position:relative;overflow:hidden}.table_day01 .tbl_area01{width:15%}.table_day01 .tbl_area02{width:85%;border:solid 1px #ccc;border-bottom:none}.table_day01 th.tht_time{border:solid 1px #ccc;border-right:none;font-weight:bold;color:#777;background:linear-gradient(to bottom,#fff 0%,#eaeaea 100%);width:15%;box-sizing:border-box;padding:5px}.table_hour01{width:100%}.table_hour01 td{padding:5px}.table_hour01 th{font-weight:bold;color:#777;background:linear-gradient(to bottom,#fff 0%,#eaeaea 100%);box-sizing:border-box;padding:5px}.table_hour01 .color1{color:#f00}.table_hour01 .category,.table_dummy .category{width:15%;text-align:center;border-right:solid 1px #ccc}.table_hour01 .category img{display:block;width:100%;height:auto}.table_hour01 td.category,.table_dummy td.category{padding:5px 2px}.pill{display:flex;position:relative;align-items:center;justify-content:center;box-sizing:border-box;width:1px;min-width:100%;height:1.9em;contain:inline-size;padding:.3em 1em;border-radius:99px;color:#fff;font-weight:bold;font-size:84%;line-height:1.3;white-space:nowrap;overflow:hidden}.pill span{flex:none;transform-origin:50% 50%}.pill span.two{line-height:1.05;text-align:center}.k0{background:#e05252}.k1{background:#ab5bd8}.k2{background:#ef7b02}.k3{background:#e6ad01}.k4{background:#3298ed}.k5{background:#837502}.k6{background:#a24c4f}.k7{background:#70ae28}.k8{background:#dc53bd}.pill.got{background:#999}.table_hour01 .limit,.table_dummy .limit{width:18%;text-align:center}.table_hour01 .level,.table_dummy .level{width:15%;border-left:solid 1px #ccc}.table_dummy{width:100%;position:absolute;top:0;left:0}.table_dummy td{padding:5px}.table_day01 th p{padding:3px 12px}.table_day01 td p{padding:0 5px}.cld_ttl01{background-color:#000;font-weight:bold;padding:3px 6px;margin:0 0 10px 0;color:#fff}.check{display:inline-block;padding:0 4px 4px 0}.ttl_chk{margin:15px 0 3px 0}.chk_block{padding:0 5px}.filter_block{padding:15px 0}.filter_block input{vertical-align:middle}.filter_block .hr_line{margin:5px 0;border-top:solid 1px #666}.filter_check{display:inline-block;padding:3px 5px 3px 0}";
const SCRIPT: &str = r##"var WEEK=['Sun','Mon','Tue','Wed','Thu','Fri','Sat'],NAMES=['Cat Unit','Evolution','Cat Food','Item','XP','Evolve Material','Talent Orb','Cat Ticket','Event Ticket'],OWNED=[' (Collect)',' (Unlock)'],ROOMY=0.84,high=null,KINDS=['ctg00','ctg01','ctg02','ctg03','ctg04','ctg05','ctg06','ctg07','ctg08'],DAY=86400,JAPAN=54000,origin=0,slots=[],groups=[],group=null;
function all(query,root){return Array.prototype.slice.call((root||document).querySelectorAll(query))}
function pick(day){all('.cld_box01').forEach(function(box,i){box.style.display=i==day?'block':'none'});all('.cld_menu01 li').forEach(function(tab,i){tab.className=i==day?'current':''});fit()}
function label(kind,got){return NAMES[kind]+(got?OWNED[kind]:'')}
function raised(text,look){
if(high!==null)return high;
high=0;
try{
var ink=document.createElement('canvas').getContext('2d');ink.font=look.fontWeight+' '+look.fontSize+' '+look.fontFamily;
var size=ink.measureText('H'),up=size.fontBoundingBoxAscent,down=size.fontBoundingBoxDescent,range=document.createRange();
range.selectNodeContents(text);
var line=range.getBoundingClientRect(),box=text.getBoundingClientRect();
if(up>0&&line.height>0){var rise=Math.abs(line.height-Math.round(up)-Math.round(down))<0.6?Math.round(up):line.height*up/(up+down);high=box.top+box.height/2-(line.top+rise-size.actualBoundingBoxAscent/2)}
}catch(error){}
return high}
function halves(name){
var best=null,at=name.indexOf(' ');
while(at>0){var longer=Math.max(at,name.length-at-1);if(!best||longer<best[2])best=[name.slice(0,at),name.slice(at+1),longer];at=name.indexOf(' ',at+1)}
return best}
function fit(){
var ratio=window.devicePixelRatio||1;
all('.pill').forEach(function(pill){
var text=pill.firstChild,look=getComputedStyle(pill),room=pill.clientWidth-parseFloat(look.paddingLeft)-parseFloat(look.paddingRight);
if(!(room>0))return;
var name=label(pill.getAttribute('data-kind'),pill.className.indexOf('got')>=0),cut=halves(name);
pill.style.top='';text.style.transform='';text.className='';text.innerHTML=name;
var lift=raised(text,look),scale=Math.min(1,room/text.offsetWidth);
if(scale<1&&cut){
text.className='two';text.innerHTML=cut[0]+'<br>'+cut[1];
var twice=Math.min(1,room/text.offsetWidth,pill.clientHeight*ROOMY/text.offsetHeight);
if(twice>=scale)scale=twice;else{text.className='';text.innerHTML=name}}
text.style.transform='translateY('+Math.round(lift*scale*ratio)/ratio+'px)'+(scale<1?' scale('+scale+')':'');
var edge=(pill.getBoundingClientRect().top+(window.pageYOffset||0))*ratio;
pill.style.top=(Math.round(edge)-edge)/ratio+'px'})}
function icon(kind,got){var picture=PICS[(got?'g':'c')+kind];return picture?'<img src="'+picture+'" alt="">':'<span class="pill k'+kind+(got?' got':'')+'" data-kind="'+kind+'"><span>'+label(kind,got)+'</span></span>'}
function setVisible(name,visible){var list=document.getElementsByName(name);for(var i=0;i<list.length;i++)list[i].style.display=visible?'inline-block':'none'}
function setTime(time){
var now=new Date(time*1000),tabs=document.getElementsByName('date_str'),boxes=all('.cld_box01');
origin=new Date(now.getFullYear(),now.getMonth(),now.getDate()).getTime();slots=[];groups=[];group=null;
for(var day=0;day<boxes.length;day++){
var date=new Date(origin+day*DAY*1000),html='<table class="table_day01"><tr><th class="tbl_area01 tht_time">Start Time</th><th class="tbl_area02"><table class="table_hour01"><tr><th class="category">Category</th><th class="event">Event</th><th class="level">Difficulty</th></tr></table></th></tr>';
tabs[day].innerHTML='<p>'+(date.getMonth()+1)+'/'+date.getDate()+'（'+WEEK[date.getDay()]+'）</p>';
slots[day]=[];
for(var hour=0;hour<24;hour++){slots[day][hour]='';html+='<tr><td class="hour"><p>'+hour+':00～</p></td><td class="detail"><table class="table_dummy"><tr><td class="category">&nbsp;</td><td class="event"></td><td class="limit"></td><td class="level"></td></tr></table><table class="table_hour01 real"></table></td></tr>'}
boxes[day].innerHTML=html+'</table>'}
boxes[0].firstChild.rows[now.getHours()+1].style.border='solid 2px #f00'}
function period(from,to){
var length=to-from,hours=Math.floor(length/3600),days=length/DAY;
if(hours<=24)return'('+hours+' hrs)<br>';
if(days>1&&days<=31)return Math.round((from-JAPAN)%DAY==0&&(to-JAPAN)%DAY==0?days-1:days)+' Day(s) Left';
return''}
function setEventList(list){
for(var i=0;i<list.length;i++){
var row=list[i],day=Math.floor((row[0]*1000-origin)/(DAY*1000));
if(day<0||day>=slots.length)continue;
var kind=row[5],known=kind>=0&&kind<KINDS.length,name=known?KINDS[kind]:'ctg_none',level='-';
if(row[9]==false)name+=' ctg_incomplete';
if(row[6]>0)level='★'+row[6]+(row[6]==row[7]?'':'～'+row[7]);
slots[day][new Date(row[0]*1000).getHours()]+='<tr class="'+name+'"><td class="category">'+(known?icon(kind,kind<2&&row[8]==true):'-')+'</td><td class="event"><span class="color'+row[4]+'">'+row[3]+'</span></td><td class="limit">'+period(row[0],row[1])+'</td><td class="level">'+level+'</td></tr>'}}
function setCategory(name,color){
group={name:name,color:color,maps:[]};
for(var i=0;i<groups.length;i++)if(groups[i].name==name){groups[i]=group;return}
groups.push(group)}
function setMap(id,name,checked){if(group)group.maps.push({id:id,name:name,checked:checked})}
function updateTable(){
all('.cld_box01').forEach(function(box,day){all('.real',box).forEach(function(table,hour){if(slots[day]&&slots[day][hour])table.innerHTML=slots[day][hour]})});
var html='',settings=document.getElementById('notification_settings');
groups.forEach(function(listed){
html+='<p class="ttl_chk"><span style="color:'+listed.color+'" class="fw">●'+listed.name+'</span></p>';
listed.maps.forEach(function(map){html+='<span class="check"><label><input type="checkbox" value="'+map.id+'"'+(map.checked?' checked':'')+'>'+map.name+'</label></span>'})});
settings.innerHTML=html;fit();
all('input',settings).forEach(function(box){box.onchange=function(){location.href='ponos-api://notification/?id='+box.value+'&value='+(box.checked?1:0)}});
filter()}
function setFilter(labels){
for(var kind=0;kind<NAMES.length&&kind+2<labels.length;kind++)NAMES[kind]=labels[kind+2];
all('.pill').forEach(function(pill){pill.firstChild.innerHTML=label(pill.getAttribute('data-kind'),pill.className.indexOf('got')>=0)});fit();
var order=labels.slice(2).concat([labels[1],labels[0]]);
all('.filter_check label').forEach(function(label,i){var box=label.firstChild;label.innerHTML='';label.appendChild(box);if(i<order.length)label.insertAdjacentHTML('beforeend',order[i])})}
function filter(){
var kinds=[],incomplete=false;
all('.filter_check input').forEach(function(box){if(!box.checked)return;if(box.value=='ctg_incomplete')incomplete=true;else kinds.push(box.value)});
all('.real tr').forEach(function(row){
var names=row.className.split(' '),shown=kinds.length==0;
for(var i=0;i<kinds.length;i++)if(names.indexOf(kinds[i])>=0)shown=true;
if(incomplete&&names.indexOf('ctg_incomplete')<0)shown=false;
row.style.display=shown?'':'none'})}
all('.cld_menu01 li').forEach(function(tab,day){tab.onclick=function(){pick(day)}});
all('.filter_check input').forEach(function(box){box.onchange=filter});
window.onresize=fit;
pick(0);"##;
const FILTERS: [(&str, &str); 11] = [
    ("ctg00", ""),
    ("ctg01", ""),
    ("ctg02", ""),
    ("ctg03", ""),
    ("ctg04", ""),
    ("ctg05", " name=\"clear_japan3\""),
    ("ctg06", " name=\"clear_world3\""),
    ("ctg07", ""),
    ("ctg08", ""),
    ("ctg_none", ""),
    ("ctg_incomplete", ""),
];
const SEPARATED: usize = 10;
const ICONS_NOTE: &str = "※ Icons displayed when a “Cat Unit” or “Evolution” have already been unlocked will be different in appearance.";
const NOTICE_INTRO: &str = "Select the checkbox to the left of an event’s name to receive an alert notice when it becomes available.<br>Selected notices will be saved upon closing the Event Calendar.";
const NOTICE_NOTES: [&str; 7] = [
    "You can set an alert on an event up to one week in advance.",
    "Once an upper limit for the number of set alerts is reached, no further alerts can be set.",
    "You will not receive alerts while actively playing the game.",
    "No alert will be given if the chosen event is currently active.",
    "Alerts may not be received if there are issues with your device's network status.",
    "The event schedule may change. If an alert has been set, the timing of the relevant alert may be rescheduled to match the new event time.",
    "Once all Superior Treasures in a given chapter have been collected, Treasure Fest events will no longer appear for that chapter.",
];
pub(super) fn page(url: &str) -> Option<Page> {
    let rest = url.strip_prefix(PAGES)?;
    let (path, _) = rest.split_once('?').unwrap_or((rest, ""));
    let (lang, file) = path.split_once('/')?;
    if file != FILE {
        return None;
    }

    Some(page::build("schedule page built", |icons| render(icons, lang)))
}

fn render(icons: &mut Icons, lang: &str) -> String {
    let mut html = String::new();
    let _ = write!(html, "{HEAD}<style>{STYLE}</style></head><body>");
    let _ = write!(html, "<div id=\"wrapper\"><div id=\"event\"><h3>Event Calendar</h3><article><div class=\"content\"><div class=\"block\"><p id=\"anc01\" class=\"cld_ttl01\">Event Schedule</p><div class=\"calender01\"><div class=\"cld_menu01\"><ul>");
    for _ in 0..DAYS {
        let _ = write!(html, "<li name=\"date_str\"></li>");
    }
    let _ = write!(html, "</ul></div><div class=\"filter_block\">");
    for (i, (value, name)) in FILTERS.iter().enumerate() {
        if i == SEPARATED {
            let _ = write!(html, "<p class=\"hr_line\"></p>");
        }
        let _ = write!(html, "<span class=\"filter_check\"{name}><label><input type=\"checkbox\" value=\"{value}\"></label></span> ");
    }
    let _ = write!(html, "</div>");
    for _ in 0..DAYS {
        let _ = write!(html, "<div class=\"cld_box01\"></div>");
    }
    let _ = write!(html, "<br><span class=\"fs76\">{ICONS_NOTE}</span></div><br><div><div><p id=\"anc03\" class=\"cld_ttl01\">Event Notice Settings</p></div>{NOTICE_INTRO}<div class=\"chk_block\"><div id=\"notification_settings\"></div></div><br><span class=\"fs76\">");
    for note in NOTICE_NOTES {
        let _ = write!(html, "※ {note}<br>");
    }
    let _ = write!(html, "</span></div><br></div></div></article></div></div><script>var PICS={{{}}};{SCRIPT}</script></body></html>", pictures(icons, lang));
    html
}

fn pictures(icons: &mut Icons, lang: &str) -> String {
    let mut found = String::new();
    for kind in 0..KINDS {
        for (key, tail) in PICTURED.iter().take(if kind < OWNABLE { PICTURED.len() } else { 1 }) {
            let picture = [lang, "en"].iter().find_map(|lang| icons.optional(&format!("category_icon{kind:02}{tail}_{lang}.png")));
            if let Some(Picture::Inline(data)) = picture {
                let _ = write!(found, "{key}{kind}:\"{data}\",");
            }
        }
    }
    found
}
