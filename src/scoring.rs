//! منطق النقاط: لا يعتمد على الواجهة ولا على قاعدة البيانات.
#[derive(Clone, Debug, PartialEq)]
pub struct Event { pub player: usize, pub delta: i32, pub before: i32, pub after: i32, pub at: i64 }

#[derive(Clone, Debug, PartialEq)]
pub struct Game { pub names: Vec<String>, pub events: Vec<Event>, pub allow_negative: bool }

impl Game {
    pub fn new(names: Vec<String>) -> Result<Self, &'static str> {
        let names: Vec<String> = names.iter().map(|n| n.trim().to_string()).collect();
        if !(2..=4).contains(&names.len()) { return Err("عدد اللاعبين من 2 إلى 4"); }
        if names.iter().any(|n| n.is_empty() || n.chars().count() > 20) { return Err("أدخل اسماً لكل لاعب (20 حرفاً كحد أقصى)"); }
        Ok(Self { names, events: vec![], allow_negative: false })
    }
    pub fn score(&self, p: usize) -> i32 {
        self.events.iter().rev().find(|e| e.player == p).map_or(0, |e| e.after)
    }
    pub fn summary(&self) -> String {
        self.names.iter().enumerate().fold(String::from("نتائج مباراة الدومينو\n"),
            |s, (i, n)| format!("{s}\n{n}: {} نقطة", self.score(i)))
    }
    pub fn add(&mut self, p: usize, input: &str, subtract: bool, at: i64) -> Result<(), &'static str> {
        if p >= self.names.len() { return Err("اختر لاعباً"); }
        if input.is_empty() || !input.bytes().all(|b| b.is_ascii_digit()) { return Err("أدخل رقماً صحيحاً"); }
        let v: i32 = input.parse().map_err(|_| "الرقم كبير جداً")?;
        if v == 0 { return Err("لا يمكن تسجيل صفر"); }
        let delta = if subtract { -v } else { v };
        let before = self.score(p);
        let after = before.checked_add(delta).ok_or("تجاوز الحد المسموح")?;
        if after < 0 && !self.allow_negative { return Err("الرصيد لا يقبل السالب"); }
        self.events.push(Event { player: p, delta, before, after, at });
        Ok(())
    }
    /// يحذف عملية ثم يعيد حساب كل الأرصدة. لا يغير شيئاً عند الفشل.
    pub fn remove(&mut self, index: usize) -> Result<(), &'static str> {
        if index >= self.events.len() { return Err("لا توجد عملية"); }
        let mut events = self.events.clone();
        events.remove(index);
        let mut totals = [0i32; 4];
        for e in &mut events {
            e.before = totals[e.player];
            e.after = e.before.checked_add(e.delta).ok_or("تجاوز الحد المسموح")?;
            if e.after < 0 && !self.allow_negative { return Err("الحذف يجعل الرصيد سالباً"); }
            totals[e.player] = e.after;
        }
        self.events = events;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn game() -> Game { Game::new(vec!["أ".into(), "ب".into()]).unwrap() }
    #[test] fn add_subtract_undo() {
        let mut g = game();
        g.add(0, "40", false, 0).unwrap();
        g.add(0, "25", false, 0).unwrap();
        g.add(0, "20", true, 0).unwrap();
        assert_eq!((g.score(0), g.score(1)), (45, 0));
        g.remove(2).unwrap();
        assert_eq!(g.score(0), 65);
    }
    #[test] fn share_text() {
        let mut g = game();
        g.add(1, "95", false, 0).unwrap();
        assert!(g.summary().ends_with("أ: 0 نقطة\nب: 95 نقطة"));
    }
    #[test] fn rejects_bad_input() {
        let mut g = game();
        for s in ["", "0", "-5", "x", "99999999999"] { assert!(g.add(0, s, false, 0).is_err()); }
        assert!(g.add(0, "1", true, 0).is_err());
        assert!(Game::new(vec!["أ".into()]).is_err());
    }
    #[test] fn delete_keeps_consistency() {
        let mut g = game();
        g.add(0, "10", false, 0).unwrap();
        g.add(0, "5", true, 0).unwrap();
        assert!(g.remove(0).is_err());
        assert_eq!(g.score(0), 5);
    }
}
