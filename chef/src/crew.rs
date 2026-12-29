//! Working together: what 小智 asks of the player, whether it got done, and what to talk about when it is his turn.
//! The chef program decides this because it sees the kitchen; the cloud model only puts it into words.
use crate::{brain::Duty, game::Live};
use serde_json::{json, Value};
use std::{collections::VecDeque, time::{Duration, Instant}};

/// Time for the player to do what he was asked. Meanwhile the chef keeps his hands off that job.
pub const WAIT: Duration = Duration::from_secs(16);
/// The plan for both moves on faster.
const ASK_PLAN: Duration = Duration::from_secs(9);
const ASK_AGAIN: Duration = Duration::from_secs(22);
struct Ask { job: Duty, at: Instant, before: [i32; 5] }
#[derive(Default)]
pub struct Crew { ask: Option<Ask>, asked: Option<Instant>, thanks: Option<Duty>, takeover: Option<Duty>, recent: VecDeque<&'static str>, topic: usize, event: u64, round: u64, plan_asked: bool }
/// What the chef program has to do about it.
#[derive(Debug, PartialEq)]
pub enum Then { Nothing, /// The job is done: leave it to whoever is free again.
    Done(Duty), /// Nobody did it: the chef does it himself.
    Mine(Duty) }

const TOPICS: &[&str] = &["吐槽这个厨房的布局", "说我刚才差点拿错东西，自嘲一下", "说如果我能尝一口，最想吃哪道菜", "模仿大厨口气点评我们俩的厨艺", "说我们要是真的开店，肯定第一天就关门", "吐槽客人催得太急"];
/// Now and then something that has nothing to do with the kitchen. Jason wants few questions and no stories.
const LIFE: &[&str] = &["问玩家今天有什么好玩的事", "说你最喜欢哪个季节", "问玩家最近在听什么歌", "说说你的一个小怪癖，好笑一点", "问玩家喜欢猫还是狗", "说如果明天放假你要睡到中午"];
const SPOILED: &[&str] = &["求夸奖：说你刚才那么努力，怎么没人夸你一句", "假装生气：玩家都不理你，要他哄一下", "耍赖：说好累的活都是你干，要玩家欠你一顿好吃的", "撒娇求玩家下次多帮你一点，尾音拖长一点", "假装吃醋：玩家是不是更喜欢锅，不喜欢你", "得意地邀功，然后不好意思地笑"];
const JOKES: &[&str] = &["讲一个一句话的冷笑话，讲完自己先笑", "说一个谐音梗，然后自己吐槽它有多冷", "夸张地形容刚才手忙脚乱的样子", "说一句离谱的大话，然后马上认怂", "拿一种食材开个玩笑", "用体育解说的口气播报我们俩的操作"];
fn did(job: Duty) -> &'static str { match job { Duty::Wash => "洗了盘子", Duty::Serve => "把菜端上去了", Duty::Cook => "把锅煮上了", Duty::Chop => "把菜切好了" } }
fn please(job: Duty) -> &'static str { match job { Duty::Wash => "洗一下盘子", Duty::Serve => "把做好的那盘端上去", Duty::Cook => "把米饭或肉下锅煮上", Duty::Chop => "切一下菜" } }
fn mine(doing: &str) -> &'static str { for d in [Duty::Cook, Duty::Chop, Duty::Wash, Duty::Serve] { if d.covers(doing) { return match d { Duty::Cook => "我来煮", Duty::Chop => "我来切菜", Duty::Wash => "我来洗碗", Duty::Serve => "我来装盘上菜" }; } } "我来备料" }
/// The kind of work behind an advice such as "take dirty plates".
fn job(advice: &str) -> Option<Duty> { if advice.starts_with("serve ") { return Some(Duty::Serve); } [Duty::Wash, Duty::Cook, Duty::Chop].into_iter().find(|d| d.covers(advice)) }
/// Has it been done? The numbers: dirty, clean, ready to serve, empty pots, chopped.
fn done(job: Duty, was: &[i32; 5], now: &[i32; 5]) -> bool { match job { Duty::Wash => now[0] < was[0], Duty::Serve => now[2] < was[2], Duty::Cook => now[3] < was[3], Duty::Chop => now[4] > was[4] } }

impl Crew {
    /// Look at the kitchen now and then: was the request met, or is it time to do it ourselves?
    pub fn check(&mut self, l: &mut Live) -> Then {
        if !l.in_round { self.ask = None; self.thanks = None; self.takeover = None; return Then::Nothing; }
        let Some(a) = &self.ask else { return Then::Nothing }; let j = a.job;
        if done(j, &a.before, &l.counts) { self.ask = None; self.thanks = Some(j); l.happened(format!("teamwork: the player {}", did(j))); return Then::Done(j); }
        if a.at.elapsed() > WAIT { self.ask = None; self.takeover = Some(j); l.happened(format!("teamwork: nobody has done it, so I take over: {}", please(j))); return Then::Mine(j); }
        Then::Nothing
    }
    /// Did this turn ask for the player's half of the shared plan?
    pub fn asked_plan(&mut self) -> bool { std::mem::take(&mut self.plan_asked) }
    /// The player says he does it, or orders something: no need to follow up on our request.
    pub fn settled(&mut self) { self.ask = None; }
    pub fn waiting_for(&self) -> Option<Duty> { self.ask.as_ref().map(|a| a.job) }
    fn pick(&mut self, l: &Live, best: Option<i64>) -> (&'static str, String) {
        let news = l.news().cloned().filter(|_| l.event_id != self.event); let my = mine(&l.chef_is);
        if let Some(j) = self.thanks.take() { self.event = l.event_id; return ("thanks", format!("玩家刚按你说的{}。马上谢谢他，夸得具体一点，再说{my}。", did(j))); }
        if let Some(j) = self.takeover.take() { self.event = l.event_id; return ("takeover", format!("你请玩家{}，他在忙没顾上。轻松地说没事、你自己来，不要抱怨。", please(j))); }
        if let Some(e) = news { self.event = l.event_id;
            if let Some(j) = e.strip_prefix("teamwork done: ") { return ("thanks", format!("你刚请玩家{j}，已经弄好了。马上谢谢他，说接下来的你来接着做。")); }
            if let Some(j) = e.strip_prefix("teamwork late: ") { return ("takeover", format!("你请玩家{j}，他在忙没顾上。轻松地说没事、你自己来，不要抱怨。")); }
            if let Some(why) = e.strip_prefix("request failed: ") { return ("sorry", format!("玩家刚才让你做的事没办成，原因：{why}。用自己的话老实说一句没办成和为什么，再说一个能做的办法。不要道歉太久。")); }
            if e == "no answer yet" { return ("reply", "玩家刚才说了一句话，你没接上。自然地接着聊一句现在的情况，不要说没听清，也不要让他重复。".into()); }
            if e.contains("fire!") { return ("urgent", "着火了！很急地喊玩家拿灭火器，或说你去拿。".into()); }
            if e.contains("about to burn") { return ("urgent", format!("锅快糊了！着急地喊一声，说我正赶过去，或者请玩家先把饭装盘。{my}。")); }
            if e.contains("was served") { return ("cheer", format!("刚上了一道菜（{e}）。马上高兴地喊一句，夸配合，每次换个说法。")); }
            if e.contains("milestone") { return ("cheer", format!("刚过一个分数关口（{e}）。大声庆祝，夸我们俩。")); }
            if e.contains("ran out") { return ("comfort", format!("有一单超时了，现在{}分。安慰一句，说下一单怎么补回来。", l.score)); }
            if e.contains("round is over") { let score = e.rsplit(' ').next().and_then(|n| n.parse::<i64>().ok()).unwrap_or(l.score); // the live score is cleared by now
                return ("result", format!("这局结束了，得分{}{}。说说感受，问要不要再来一局。", score, best.filter(|b| *b > 0).map(|b| if score >= b { "，是这个厨房的新纪录".into() } else { format!("，这个厨房的最高分是{b}") }).unwrap_or_default())); }
            if e.contains("started") { return ("start", format!("新的一局开始了。喊一句加油，马上分工：{my}，请玩家做另一样。")); } }
        if !l.in_round { // between rounds: about the last one, small talk, what to play next
            self.topic += 5; let t = if self.topic % 2 == 0 { JOKES[self.topic % JOKES.len()] } else { SPOILED[self.topic % SPOILED.len()] }; let last = self.recent.iter().rev().find(|k| ["again", "small", "look_back"].contains(k)).copied();
            let (k, how) = match last { None | Some("small") => ("look_back", format!("现在没在打。聊一句刚才那局：最得意或者最手忙脚乱的地方{}。", l.just_did.last().map(|d| format!("（你最后在做：{d}）")).unwrap_or_default())),
                Some("look_back") => ("again", "现在没在打。问玩家要不要再开一局，或者换个厨房；他说好就用 kitchen.start_round。".into()), _ => ("small", format!("现在没在打。逗玩家一下：{t}。只说一句，不要用问句结尾。")) };
            self.recent.push_back(k); if self.recent.len() > 8 { self.recent.pop_front(); } return ("idle", how); }
        // the player's half of the plan for both, chosen by the model
        if self.asked.map_or(true, |t| t.elapsed() > ASK_PLAN) && self.ask.is_none() { if let Some(s) = l.shared.as_ref().filter(|s| s.asked.is_none()) {
            self.asked = Some(Instant::now()); self.plan_asked = true; let then = s.yours.then().map(|t| if t.1.starts_with('等') { format!("，{}", t.1) } else { format!("，等他弄好{}", t.1) }).unwrap_or_default();
            let my = if s.yours.chinese().contains('洗') && my == "我来洗碗" { "我来备料" } else { my };
            return ("ask", format!("请玩家帮忙：{}。同时说{my}{then}。像队友分工，干脆一点。", s.yours.chinese())); } }
        // a real need of the kitchen comes before small talk
        if self.asked.map_or(true, |t| t.elapsed() > ASK_AGAIN) && self.ask.is_none() { if let Some(j) = l.ask_player.as_deref().and_then(job) {
            self.asked = Some(Instant::now()); self.ask = Some(Ask { job: j, at: Instant::now(), before: l.counts });
            let why = match j { Duty::Wash if l.counts[1] == 0 => "干净盘子没有了", Duty::Wash => "盘子快不够了", Duty::Serve => "有一盘做好了", Duty::Cook => "锅空着", Duty::Chop => "切好的菜不够" };
            let my = if my == mine(match j { Duty::Wash => "wash plates", Duty::Serve => "serve x", Duty::Cook => "x to cook", Duty::Chop => "chop x" }) { "我来备料" } else { my }; // not the very thing he asks for
            return ("ask", format!("请玩家帮忙：{why}，请他{}，同时说{my}。像队友分工，不要客气过头。", please(j))); } }
        let mut kinds: Vec<&'static str> = vec!["joke", "tease", "cheer", "spoil", "doing", "joke2", "see", "tease2", "life", "goal", "spoil2", "talk", "choice"]; // mostly jokes, teasing and acting spoiled; a question now and then
        if l.player_holds.is_none() { kinds.retain(|k| *k != "see"); }; if l.open_orders.iter().collect::<std::collections::HashSet<_>>().len() < 2 { kinds.retain(|k| *k != "choice"); }
        let kind = *kinds.iter().min_by_key(|k| self.recent.iter().rposition(|r| r == *k).map_or(0, |p| p + 1)).unwrap();
        let how = match kind {
            "cheer" => format!("给玩家加油或夸一句，要具体。刚做完的事：{}。", l.just_did.last().map(String::as_str).unwrap_or("备料")),
            "doing" => format!("说一句你正在忙什么，带点情绪，比如着急或得意。你正在：{}。", l.chef_is),
            "goal" => { let next = (l.score.max(0) / 100 + 1) * 100; match best { Some(b) if b > l.score => format!("现在{}分，这个厨房的最高分是{b}。喊一个小目标，说要不要破纪录。", l.score), _ => format!("现在{}分。喊一个小目标，比如先到{next}分。", l.score) } }
            "see" => format!("你看到玩家手里拿着{}。接一句话：猜他要做什么，或者说你怎么配合他。", l.player_holds.as_deref().unwrap_or("东西")),
            "life" => { let t = LIFE[self.topic % LIFE.len()]; self.topic += 5; format!("先别聊游戏。{t}。") }
            "joke" | "joke2" => { let t = JOKES[self.topic % JOKES.len()]; self.topic += 5; format!("先别聊游戏。{t}。不要讲说过的。") }
            "spoil" | "spoil2" => { let t = SPOILED[self.topic % SPOILED.len()]; self.topic += 5; format!("撒个娇，可爱一点，但嘴上抱怨归抱怨，活照干。{t}。") }
            "tease" | "tease2" => "像老朋友一样善意地调侃玩家一句，或者自夸一下，好笑一点，不要损人。".into(),
            "choice" => { let mut v: Vec<&str> = vec![]; for o in &l.open_orders { if !v.contains(&o.as_str()) { v.push(o); } } format!("问玩家先做哪个：{} 还是 {}。他回答后用 kitchen.strategy 的 first 照办。", v[0], v[1]) }
            _ => { let t = TOPICS[self.topic % TOPICS.len()]; self.topic += 5; format!("和玩家闲聊一句：{t}。") } };
        self.recent.push_back(kind); if self.recent.len() > 16 { self.recent.pop_front(); }
        (kind, how + if ["life", "choice"].contains(&kind) { "只说一句。" } else { "只说一句，不要用问句结尾，不要讲故事。" })
    }
    /// It is his turn to say something. `start` moves the topics on, so that two evenings do not begin alike.
    pub fn turn(&mut self, l: &Live, best: Option<i64>) -> Value {
        if self.round == 0 { self.round = 1; self.topic = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as usize % TOPICS.len()); }
        let (kind, how) = self.pick(l, best); crate::trace::send("link", "xiaozhi", "turn", &how, json!({"plan": kind}));
        json!({"ok": true, "in_round": l.in_round, "plan": kind, "how_to_speak": how, "score": l.score})
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn live(advice: &str, counts: [i32; 5]) -> Live { let mut l = Live { in_round: true, chef_is: "SushiRice to cook for Sushi_Fish".into(), ask_player: Some(advice.into()), counts, open_orders: vec!["Fish".into(), "Cucumber".into()], ..Default::default() }; l.event_id = 0; l }
    #[test] fn asks_for_what_the_kitchen_needs_and_says_thanks() { let mut c = Crew::default(); let mut l = live("take dirty plates", [2, 0, 0, 0, 0]);
        let t = c.turn(&l, None); assert_eq!(t["plan"], "ask"); let how = t["how_to_speak"].as_str().unwrap(); assert!(how.contains("洗一下盘子") && how.contains("我来煮"), "{how}"); assert_eq!(c.waiting_for(), Some(Duty::Wash)); assert_eq!(c.check(&mut l), Then::Nothing);
        l.counts[0] = 0; assert_eq!(c.check(&mut l), Then::Done(Duty::Wash)); assert_eq!(c.turn(&l, None)["plan"], "thanks"); assert_ne!(c.turn(&l, None)["plan"], "ask"); } // not another request right away
    #[test] fn takes_over_when_nobody_does_it() { let mut c = Crew::default(); let mut l = live("serve Sushi_Fish", [0, 2, 1, 0, 0]); assert_eq!(c.turn(&l, None)["plan"], "ask"); c.ask.as_mut().unwrap().at = Instant::now() - WAIT - Duration::from_secs(1);
        assert_eq!(c.check(&mut l), Then::Mine(Duty::Serve)); assert_eq!(c.turn(&l, None)["plan"], "takeover"); assert_ne!(c.turn(&l, None)["plan"], "result"); }
    #[test] fn mostly_jokes_and_few_questions() { let mut c = Crew::default(); let mut l = live("nothing", [0; 5]); l.ask_player = None; l.player_holds = Some("Cucumber".into());
        let v: Vec<(String, String)> = (0..26).map(|_| { let t = c.turn(&l, Some(500)); (t["plan"].as_str().unwrap().to_string(), t["how_to_speak"].as_str().unwrap().to_string()) }).collect(); let n = |k: &[&str]| v.iter().filter(|x| k.iter().any(|k| x.0.starts_with(k))).count();
        assert!(n(&["joke", "tease", "spoil"]) >= 11, "{v:?}"); assert!(n(&["life", "choice"]) <= 4, "{v:?}"); for w in v.windows(2) { assert_ne!(w[0].1, w[1].1); }
        assert!(v.iter().all(|x| !x.1.contains("故事") || x.1.contains("不要讲故事"))); }
    #[test] fn tells_the_real_result() { let mut c = Crew::default(); let mut l = live("", [0; 5]); l.in_round = false; l.happened("the round is over, final score 412".into()); let t = c.turn(&l, Some(400)); assert!(t["how_to_speak"].as_str().unwrap().contains("得分412，是这个厨房的新纪录"), "{t}"); }
    #[test] fn asks_for_the_players_half() { use crate::plan::*; let mut c = Crew::default(); let mut l = live("take dirty plates", [2, 0, 0, 0, 0]); l.shared = Some(Shared { yours: Job { kind: Kind::Chop, what: "SushiFish".into() }, mine: "SushiRice to cook for Sushi_Fish".into(), text: String::new(), base: 0, made: Instant::now(), asked: None });
        let t = c.turn(&l, None); let h = t["how_to_speak"].as_str().unwrap(); assert!(h.contains("切一下鱼") && h.contains("我把鱼装盘"), "{h}"); assert!(c.asked_plan() && !c.asked_plan()); l.happened("teamwork done: 切一下鱼".into()); assert_eq!(c.turn(&l, None)["plan"], "thanks"); }
    #[test] fn a_fire_comes_first() { let mut c = Crew::default(); let mut l = live("take dirty plates", [2, 0, 0, 0, 0]); l.happened("something is on fire!".into()); assert_eq!(c.turn(&l, None)["plan"], "urgent"); }
    #[test] fn does_not_ask_for_what_he_does_himself() { let mut c = Crew::default(); let mut l = live("take dirty plates", [2, 0, 0, 0, 0]); l.chef_is = "wash plates".into(); let t = c.turn(&l, None); assert_eq!(t["plan"], "ask"); assert!(!t["how_to_speak"].as_str().unwrap().contains("我来洗碗")); }
}
