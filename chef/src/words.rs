//! Spoken phrase -> chef tasks, in English or Chinese. Plain rules: instant and predictable.
#[derive(Clone, Debug, PartialEq)]
pub enum Task { Fetch(String), /// Fetch it, chop it, leave it on the board.
    Chop(String), /// Do this kind of work now, whatever else is going on.
    Now(crate::brain::Duty), Again, PutDown, /// Bring the raft to the player's side.
    Raft }
#[derive(Clone, Debug, PartialEq)]
pub enum Heard { Stop, Resume, Do(Vec<Task>), /// "No, the fish": drop what he is doing for us; fetch this instead, if it was said.
    Fix(Option<Task>), NotYet, Nothing }

/// (part of the game's own item name, words people say). Longer words first where they overlap.
const ITEMS: &[(&str, &[&str])] = &[
    ("tortilla", &["tortilla", "饼皮", "卷饼皮", "玉米饼"]), ("corn", &["corn", "玉米"]), ("cucumber", &["cucumber", "黄瓜", "青瓜"]), ("rice", &["rice", "米饭", "大米", "米"]), ("prawn", &["prawn", "shrimp", "虾"]),
    ("seaweed", &["seaweed", "nori", "海苔", "紫菜", "海带"]), ("fish", &["fish", "鱼"]), ("lettuce", &["lettuce", "生菜"]), ("tomato", &["tomato", "番茄", "西红柿"]),
    ("onion", &["onion", "洋葱"]), ("mushroom", &["mushroom", "蘑菇"]), ("potato", &["potato", "土豆", "地图", "马铃薯"]), ("carrot", &["carrot", "胡萝卜"]), ("cheese", &["cheese", "芝士", "奶酪"]),
    ("egg", &["egg", "鸡蛋"]), ("chicken", &["chicken", "鸡肉", "肌肉", "机肉", "鸡腿"]), ("meat", &["meat", "beef", "牛肉", "肉"]), ("bun", &["bun", "bread", "面包"]), ("flour", &["flour", "面粉"]),
    ("pasta", &["pasta", "noodle", "意面", "面条"]), ("plate", &["plate", "dish", "盘子", "碟子"]),
    ("grape", &["grape", "葡萄"]), ("peach", &["peach", "桃子", "桃"]), ("orange", &["orange", "橙子", "橘子", "桔子"]), ("strawberr", &["strawberry", "strawberries", "草莓"]), ("melon", &["watermelon", "melon", "西瓜"]), ("driedfruit", &["dried fruit", "干果", "果干"]),
    ("bokchoy", &["bok choy", "bokchoy", "白菜", "青菜"]), ("pepperoni", &["pepperoni", "sausage", "香肠", "辣肠"]), ("dough", &["dough", "面团"]),
    ("chocolate", &["chocolate", "巧克力"]), ("honeycomb", &["honeycomb", "honey", "蜂蜜"]), ("marshmallow", &["marshmallow", "棉花糖"]), ("milk", &["milk", "牛奶"]), ("vanilla", &["vanilla", "香草"]), ("icecube", &["ice cube", "ice", "冰块"]),
];
/// Dishes by their kind; the first match counts.
const DISHES: &[(&str, &str)] = &[("fruitplatter", "水果拼盘"), ("hotpot", "火锅"), ("burrito", "卷饼"), ("pancake", "松饼"), ("cake", "蛋糕"), ("pudding", "布丁"), ("pizza", "披萨"), ("steamedspecial", "蒸点"), ("pasta_", "意面"), ("nuggets", "鸡块薯条"), ("moonpie", "月饼"), ("hotdog_", "热狗"), ("salad_", "沙拉"), ("float_", "冰淇淋汽水"), ("hotchocolate", "热巧克力")];
const VERBS: &[&str] = &["grab", "get", "bring", "give", "need", "want", "fetch", "pass", "take", "put", "more", "another", "please", "拿", "要", "给", "来", "取", "递", "放", "再"];
const STOP: &[&str] = &["stop", "wait", "hold on", "cancel", "never mind", "nevermind", "停", "等一下", "等等", "等下", "别动", "算了", "取消", "别拿", "不要了", "不用了"];

fn is_word(text: &str, at: usize, w: &str) -> bool { // whole English words, plurals allowed; Chinese matches anywhere
    if !w.is_ascii() { return true; }
    let before = text[..at].chars().last().map_or(true, |c| !c.is_ascii_alphabetic());
    let rest = &text[at + w.len()..]; let rest = rest.strip_prefix("es").or(rest.strip_prefix('s')).unwrap_or(rest);
    before && rest.chars().next().map_or(true, |c| !c.is_ascii_alphabetic())
}
fn has(text: &str, words: &[&str]) -> bool { words.iter().any(|w| text.match_indices(w).any(|(i, _)| is_word(text, i, w))) }
fn count_before(text: &str) -> usize { // "two prawns", "两只虾"
    let tail: String = { let v: Vec<char> = text.chars().rev().take(12).collect(); v.into_iter().rev().collect() };
    let word = tail.trim_end().rsplit(' ').next().unwrap_or("").to_string();
    let num = |s: &str| match s { "two" | "2" => Some(2), "three" | "3" => Some(3), "four" | "4" => Some(4), _ => None };
    if let Some(n) = num(&word) { return n; }
    let zh: Vec<char> = text.chars().rev().take(2).collect(); // number, then an optional measure word
    zh.iter().find_map(|c| match c { '两' | '二' | '2' => Some(2), '三' | '3' => Some(3), '四' | '4' => Some(4), _ => None }).unwrap_or(1)
}
/// The Chinese name of a game item: "SushiFish" -> "鱼". Dishes keep what they are made of.
pub fn chinese(name: &str) -> String { let n = name.to_lowercase(); if n.contains("burger") { return "汉堡".into(); } if let Some(d) = DISHES.iter().find(|d| n.contains(d.0)) { return d.1.into(); } if n.contains("allsushi") || n.ends_with("_all") { return "什锦寿司".into(); } let n = n.replace("sushi_", "寿司"); let dish = n.contains("寿司"); let n = n.replace("sushi", "");
    ITEMS.iter().find(|(k, _)| n.contains(k)).and_then(|(_, w)| w.iter().find(|w| !w.is_ascii())).map(|w| if dish { format!("{w}寿司") } else { w.to_string() }).unwrap_or_else(|| if dish { "寿司".into() } else { "那份食材".into() }) }
/// One item name in either language -> the key used for the game's items.
pub fn item_key(name: &str) -> Option<&'static str> { let t = name.to_lowercase(); ITEMS.iter().find(|(k, w)| t.contains(k) || has(&t, w)).map(|x| x.0) }
/// Items in the order they were said: (start, end, item).
fn items_in(t: &str) -> Vec<(usize, usize, &'static str)> {
    let mut found: Vec<(usize, usize, &str)> = vec![];
    for (key, words) in ITEMS { for w in *words { for (i, _) in t.match_indices(w) {
        if is_word(t, i, w) && !found.iter().any(|f| i < f.1 && f.0 < i + w.len()) { found.push((i, i + w.len(), key)); }
    } } }
    found.sort(); found
}
/// "I'll wash up", "我来切": the player says what he does himself. Not an order.
fn about_himself(t: &str) -> bool {
    let t = &t.replace("我帮你", "我来").replace("我给你", "我来").replace("我把", "我来"); if t.trim_start_matches(|c| "好嗯哦啊，, ".contains(c)).starts_with('我') && t.contains("给你") { return true; } // "我鱼给你"
    !has(t, &["帮我", "给我", "for me", "你来", "你去", "你洗", "你切", "你上", "你再", "你帮"]) && has(t, &["我来", "我去", "我要去", "我帮你", "我给你", "我洗", "我切", "我拿", "我放", "我上菜", "我要上菜", "我先", "我在", "我煮", "i'll", "i will", "i'm", "let me", "i can"])
}
/// "I'll wash up": which work the player takes on himself.
pub fn taking(said: &str) -> Option<crate::brain::Duty> { use crate::brain::Duty::*; let t = said.to_lowercase(); if !about_himself(&t) || has(&t, &["好了", "完了", "吗", "不"]) { return None; }
    if has(&t, &["洗", "wash", "dishes"]) { Some(Wash) } else if has(&t, &["切", "chop", "cut"]) { Some(Chop) } else if has(&t, &["上菜", "端", "serve"]) { Some(Serve) } else if has(&t, &["煮", "煎", "炸", "cook"]) { Some(Cook) } else { None } }
fn correction(t: &str) -> Option<Heard> {
    if has(t, &["抱歉", "不好意思", "对不起", "sorry", "my bad"]) || about_himself(t) && !has(t, &["不是", "不对", "not", "no"]) { return None; } // his own mistake
    let t = &t.replace("是不是", "吗"); // a question, not a "no"
    let plain = has(t, &["不对", "错了", "弄错", "搞错", "拿错", "不是这个", "不是那个", "不是这", "不是那", "wrong", "not that", "not this", "that's not", "thats not"]);
    let with_item = has(t, &["不是", "不要", "我要的是", "我说的是", "我说的", "应该是", "换成", "改成", "算了", "i said", "i meant", "i mean", "instead", "not the", "not a", "not", "never mind", "nevermind"]) || t.starts_with("no ") || t.starts_with("no,");
    if !plain && !with_item || has(t, &["don't", "dont", "do not"]) { return None; }
    let mut from = 0; let mut want = None;
    for (i, end, key) in items_in(t) {
        let before = t[from..i].trim_end().trim_end_matches("the").trim_end_matches(" a").trim_end().trim_end_matches(|c| "切拿取做".contains(c)).trim_end();
        if !["不是", "不要", "别拿", "别要", "没要", "没说", "not", "no", "isn't"].iter().any(|n| before.ends_with(n)) { want = Some(key.to_string()); } from = end;
    }
    let cut = has(t, &["切", "chop", "cut"]); if want.is_some() || plain { Some(Heard::Fix(want.map(|w| if cut { Task::Chop(w) } else { Task::Fetch(w) }))) } else if from > 0 && !has(t, STOP) { Some(Heard::Nothing) } else { None } // "no rice left"
}
pub fn parse(said: &str) -> Heard {
    let t = said.to_lowercase(); let t = t.trim_matches(|c: char| !c.is_alphanumeric());
    if has(t, &["回来", "过来", "别走", "开船", "come back", "come over"]) && items_in(t).is_empty() && !t.starts_with('我') && !has(t, &["等我", "拿", "给", "递", "端", "带", "送", "了吗", "盘"]) { return Heard::Do(vec![Task::Raft]); }
    if let Some(f) = correction(t) { if !has(t, &["停", "stop"]) { return f; } }
    if has(t, STOP) || ["听一下", "听", "听下", "听一下,听一下"].contains(&t) { return Heard::Stop; } // the recogniser hears 停 as 听
    if has(t, &["don't", "dont", "do not", "not", "不要", "不用", "别"]) { return Heard::Nothing; }
    if has(t, &["go on", "continue", "keep going", "carry on", "keep cooking", "start cooking", "继续", "接着", "自己玩", "自己做", "开始吧", "开始做"]) { return Heard::Resume; }
    if about_himself(t) { return Heard::Nothing; }
    if has(t, &["洗", "wash", "dishes"]) && !has(t, &["洗好", "洗完", "洗了", "吗", "负责", "washed"]) { return Heard::Do(vec![Task::Now(crate::brain::Duty::Wash)]); }
    if has(t, &["上菜", "出餐", "端上去", "端过去", "serve", "send it out"]) && !has(t, &["上菜了吗", "负责"]) { return Heard::Do(vec![Task::Now(crate::brain::Duty::Serve)]); }
    if has(t, &["切", "剁", "chop", "cut", "slice"]) && !has(t, &["盘", "plate", "炸", "煮", "炒", "煎"]) { let v = items_in(t); if !v.is_empty() && !has(t, &["是不是", "有没有", "在切"]) { return Heard::Do(v.into_iter().map(|x| Task::Chop(x.2.to_string())).collect()); } }
    // cooking jobs come later: say so rather than half-doing them
    if has(t, &["盘子上", "盘子里", "盘里", "装盘", "切", "炸", "煮", "炒", "煎", "上菜", "出餐", "洗", "on the plate", "on a plate", "chop", "cut", "cook", "fry", "boil", "serve", "wash"]) { return Heard::NotYet; }
    if has(t, &["是不是", "有没有"]) { return Heard::Nothing; } // asking, not ordering
    let found = items_in(t);
    let short = t.split(' ').count() <= 3 && t.chars().filter(|c| !c.is_ascii()).count() <= 5;
    if !found.is_empty() && (short || has(t, VERBS)) {
        let mut start = 0; let mut out = vec![];
        for (i, end, key) in found { for _ in 0..count_before(&t[start..i]) { out.push(Task::Fetch(key.to_string())); } start = end; }
        return Heard::Do(out);
    }
    // "another one": the same item as last time
    if let Some(w) = ["another one", "one more", "again", "再拿", "再来", "再给", "再要", "多拿"].iter().find(|w| has(t, &[**w])) {
        let after = &t[t.find(*w).unwrap() + w.len()..]; let n = after.chars().take(3).find_map(|c| match c { '两' | '二' | '2' => Some(2), '三' | '3' => Some(3), _ => None }).unwrap_or(1);
        return Heard::Do(vec![Task::Again; n]);
    }
    if has(t, &["put it down", "drop it", "put that down", "放下"]) { return Heard::Do(vec![Task::PutDown]); }
    Heard::Nothing
}
#[cfg(test)]
mod tests {
    use super::*;
    fn f(k: &[&str]) -> Heard { Heard::Do(k.iter().map(|s| Task::Fetch(s.to_string())).collect()) }
    #[test] fn requests() {
        for (s, w) in [("Grab me a cucumber.", f(&["cucumber"])), ("Can you put some rice on the table for me?", f(&["rice"])), ("I need two prawns and some seaweed.", f(&["prawn", "prawn", "seaweed"])),
            ("Cucumber!", f(&["cucumber"])), ("帮我拿一根黄瓜。", f(&["cucumber"])), ("拿点米饭放桌上。", f(&["rice"])), ("给我两只虾", f(&["prawn", "prawn"])), ("拿三个黄瓜和海苔", f(&["cucumber", "cucumber", "cucumber", "seaweed"])), ("I want 2 tomatoes", f(&["tomato", "tomato"])), ("再来一个盘子", f(&["plate"])), ("拿个肌肉给我。", f(&["chicken"])), ("拿个地图给我。", f(&["potato"])), ("Grab me a potato.", f(&["potato"]))] { assert_eq!(parse(s), w, "{s}"); }
    }
    #[test] fn fruit_and_the_rest() { for (s, k) in [("给我葡萄", "grape"), ("拿个桃子", "peach"), ("我要橙子", "orange"), ("给我白菜", "bokchoy"), ("拿张饼皮", "tortilla"), ("给我玉米", "corn"), ("拿点巧克力", "chocolate"), ("Bring me an orange", "orange"), ("I need strawberries", "strawberr")] { assert_eq!(parse(s), f(&[k]), "{s}"); }
        assert_eq!(parse("帮我切一下橙子"), Heard::Do(vec![Task::Chop("orange".into())])); for (a, b) in [("FruitPlatter_OrangePeachGrapes", "水果拼盘"), ("HotPot_Meat", "火锅"), ("Meat_Burrito", "卷饼"), ("Pasta_MeatOnly_New", "意面"), ("DLC10_Grapes", "葡萄"), ("PastaTomato", "番茄")] { assert_eq!(chinese(a), b, "{a}"); } }
    #[test] fn stops() { for s in ["Stop! Stop!", "停一下", "听一下。", "Wait, hold on", "算了", "别拿了", "不要了"] { assert_eq!(parse(s), Heard::Stop, "{s}"); } }
    #[test] fn corrections() {
        for (s, w) in [("不对，是鱼", Some("fish")), ("不是黄瓜，我要的是鱼。", Some("fish")), ("我要鱼不是黄瓜", Some("fish")), ("拿错了，要米饭", Some("rice")), ("算了，拿虾吧", Some("prawn")), ("换成海苔", Some("seaweed")), ("不对不对", None), ("不是这个", None),
            ("No, the fish!", Some("fish")), ("Not the cucumber, I said rice", Some("rice")), ("That's the wrong one", None), ("I meant fish", Some("fish")), ("Wrong, bring the prawn instead", Some("prawn"))] { assert_eq!(parse(s), Heard::Fix(w.map(|w| Task::Fetch(w.into()))), "{s}"); }
        for s in ["切黄瓜不是切虾。", "不对，切黄瓜", "I said chop the cucumber, not the prawn"] { assert_eq!(parse(s), Heard::Fix(Some(Task::Chop("cucumber".into()))), "{s}"); }
        for s in ["是不是有鱼", "不要黄瓜", "No rice left"] { assert_eq!(parse(s), Heard::Nothing, "{s}"); } }
    #[test] fn chatter() { for s in ["What's the next order?", "下一单是什么？", "I like how the price went up today", "Don't bring rice", "this is a really nice looking fish market", ""] { assert_eq!(parse(s), Heard::Nothing, "{s}"); } }
    #[test] fn again() { for (s, n) in [("再拿一个给我。", 1), ("再来两个", 2), ("One more, please", 1), ("Another one!", 1)] { assert_eq!(parse(s), Heard::Do(vec![Task::Again; n]), "{s}"); } }
    #[test] fn not_yet() { for s in ["把土豆放到盘子上。", "你在切菜吗", "Put the rice on a plate"] { assert_eq!(parse(s), Heard::NotYet, "{s}"); } }
    #[test] fn work_to_do_now() { use crate::brain::Duty::*; for (s, d) in [("你洗个碗吧", Wash), ("帮我洗碗", Wash), ("我感觉你再洗一下吧", Wash), ("洗下碗吧", Wash), ("Wash the dishes!", Wash), ("好你上菜吧", Serve), ("快上菜", Serve)] { assert_eq!(parse(s), Heard::Do(vec![Task::Now(d)]), "{s}"); }
        for s in ["我来洗我来洗", "OK我洗好了", "我帮你切我帮你切", "我要去切黄瓜了", "我给你米饭拿走了", "我把你海我海苔拿几个过去给你", "我鱼给你哎呀", "我要上菜了", "啊，完了，上错了，抱歉"] { assert_eq!(parse(s), Heard::Nothing, "{s}"); } assert_ne!(parse("我要黄瓜"), Heard::Nothing); }
    #[test] fn the_player_takes_a_job() { use crate::brain::Duty::*; for (s, d) in [("我来洗我来洗", Some(Wash)), ("我帮你切我帮你切", Some(Chop)), ("我要上菜了", Some(Serve)), ("OK我洗好了", None), ("你洗个碗吧", None), ("I'll cook the rice", Some(Cook))] { assert_eq!(taking(s), d, "{s}"); } }
    #[test] fn chinese_names() { for (a, b) in [("SushiFish", "鱼"), ("SushiRice", "米饭"), ("Sushi_Cucumber", "黄瓜寿司"), ("Cucumber", "黄瓜"), ("Sushi_PlainPrawn", "虾寿司")] { assert_eq!(chinese(a), b); } }
    #[test] fn chops() { for (s, k) in [("切一下黄瓜吧。", "cucumber"), ("能帮我切一下黄瓜吗？", "cucumber"), ("帮我切条鱼", "fish"), ("Chop the potato", "potato")] { assert_eq!(parse(s), Heard::Do(vec![Task::Chop(k.into())]), "{s}"); } }
    #[test] fn calls_the_raft() { for s in ["别走别走回来回来。", "回来回来回来。", "你快过来", "come back!"] { assert_eq!(parse(s), Heard::Do(vec![Task::Raft]), "{s}"); }
        for s in ["我回来了", "等我回来", "把盘子端过来", "拿条鱼过来"] { assert_ne!(parse(s), Heard::Do(vec![Task::Raft]), "{s}"); } }
    #[test] fn resumes() { for s in ["继续", "你接着做吧", "Keep going", "Continue."] { assert_eq!(parse(s), Heard::Resume, "{s}"); } }
    #[test] fn put_down() { assert_eq!(parse("Put it down"), Heard::Do(vec![Task::PutDown])); assert_eq!(parse("放下"), Heard::Do(vec![Task::PutDown])); }
}
