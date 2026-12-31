pub mod scoring;
mod db;
#[cfg(target_os = "android")]
mod share;
pub type Share = Box<dyn Fn(&str) -> Result<(), String>>;
use crate::scoring::Game;
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::{cell::RefCell, rc::Rc};
slint::include_modules!();

fn show(ui: &App, g: &Game) {
    let rows: Vec<Player> = g.names.iter().enumerate()
        .map(|(i, n)| Player { name: n.into(), score: g.score(i) }).collect();
    let old = ui.get_players();
    if old.row_count() == rows.len() {
        for (i, r) in rows.into_iter().enumerate() { old.set_row_data(i, r); }
    } else {
        ui.set_players(ModelRc::new(VecModel::from(rows)));
    }
    let log: Vec<slint::SharedString> = g.events.iter().rev()
        .map(|e| format!("{}: {:+}  ({} ← {})", g.names[e.player], e.delta, e.after, e.before).into()).collect();
    ui.set_log(ModelRc::new(VecModel::from(log)));
}

pub fn run(path: std::path::PathBuf, share: Share) -> Result<(), Box<dyn std::error::Error>> {
    let ui = App::new()?;
    let conn = db::open(&path)?;
    let saved = db::load(&conn)?;
    ui.set_can_resume(saved.is_some());
    if let Some(g) = &saved { show(&ui, g); }
    let state = Rc::new(RefCell::new((conn, saved)));

    let (s, w) = (state.clone(), ui.as_weak());
    ui.on_start(move |n, a, b, c, d| {
        let Some(ui) = w.upgrade() else { return };
        let names = [a, b, c, d].iter().take(n as usize).map(|x| x.to_string()).collect();
        let (conn, game) = &mut *s.borrow_mut();
        match Game::new(names) {
            Ok(g) => match db::save(conn, &g, true) {
                Ok(()) => { show(&ui, &g); *game = Some(g); ui.set_selected(0); ui.set_message("".into()); ui.set_screen(2); }
                Err(e) => ui.set_message(format!("تعذر الحفظ: {e}").into()),
            },
            Err(e) => ui.set_message(e.into()),
        }
    });

    let (s, w) = (state.clone(), ui.as_weak());
    ui.on_share(move || {
        let Some(ui) = w.upgrade() else { return };
        if let Some(g) = &s.borrow().1 {
            if let Err(e) = share(&g.summary()) { ui.set_message(format!("تعذرت المشاركة: {e}").into()); }
        }
    });

    // كل تعديل يطبق على نسخة، ولا يعتمد إلا بعد نجاح الحفظ
    let (s, w) = (state, ui.as_weak());
    let change = Rc::new(move |f: &dyn Fn(&mut Game) -> Result<(), &'static str>| {
        let Some(ui) = w.upgrade() else { return };
        let (conn, game) = &mut *s.borrow_mut();
        let Some(mut next) = game.clone() else { return };
        let result = f(&mut next).map_err(String::from)
            .and_then(|_| db::save(conn, &next, false).map_err(|e| format!("تعذر الحفظ: {e}")));
        match result {
            Ok(()) => { show(&ui, &next); *game = Some(next); ui.set_entry("".into()); ui.set_message("".into()); }
            Err(e) => ui.set_message(e.into()),
        }
    });
    let (c, w) = (change.clone(), ui.as_weak());
    ui.on_apply(move |sub| {
        let Some(ui) = w.upgrade() else { return };
        let (p, text) = (ui.get_selected() as usize, ui.get_entry());
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        c(&|g| g.add(p, &text, sub, now));
    });
    // الفهرس القادم من الواجهة: 0 = أحدث عملية
    ui.on_remove(move |i| change(&|g| g.remove(g.events.len().wrapping_sub(1 + i as usize))));
    ui.run()?;
    Ok(())
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let dir = app.internal_data_path().expect("no data dir");
    let app_handle = app.clone();
    slint::android::init(app).expect("slint init");
    let handle = app_handle;
    run(dir.join("domino.db"), Box::new(move |t| share::share(&handle, t).map_err(|e| e.to_string()))).expect("run");
}
