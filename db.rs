use crate::scoring::{Event, Game};
use rusqlite::{params, Connection, OptionalExtension, Result};

pub fn open(path: &std::path::Path) -> Result<Connection> {
    let c = Connection::open(path)?;
    // الترحيل الأول
    if c.query_row("PRAGMA user_version", [], |r| r.get::<_, i32>(0))? < 1 {
        c.execute_batch("BEGIN;
          CREATE TABLE match(id INTEGER PRIMARY KEY, created_at INTEGER DEFAULT (unixepoch()), updated_at INTEGER, player_count INTEGER, status TEXT);
          CREATE TABLE player(match_id INTEGER, order_index INTEGER, name TEXT, score INTEGER);
          CREATE TABLE score_event(id INTEGER PRIMARY KEY, match_id INTEGER, player_id INTEGER, delta INTEGER, score_before INTEGER, score_after INTEGER, created_at INTEGER);
          PRAGMA user_version=1; COMMIT;")?;
    }
    Ok(c)
}

/// يحفظ المباراة النشطة كاملةً في معاملة واحدة، ويؤرشف السابقة عند `fresh`.
pub fn save(c: &mut Connection, g: &Game, fresh: bool) -> Result<()> {
    let t = c.transaction()?;
    if fresh {
        t.execute("UPDATE match SET status='archived'", [])?;
        t.execute("INSERT INTO match(player_count,status) VALUES(?1,'active')", [g.names.len() as i64])?;
    }
    let id: i64 = t.query_row("SELECT id FROM match WHERE status='active'", [], |r| r.get(0))?;
    t.execute("UPDATE match SET updated_at=unixepoch() WHERE id=?1", [id])?;
    t.execute("DELETE FROM player WHERE match_id=?1", [id])?;
    t.execute("DELETE FROM score_event WHERE match_id=?1", [id])?;
    for (i, n) in g.names.iter().enumerate() {
        t.execute("INSERT INTO player VALUES(?1,?2,?3,?4)", params![id, i as i64, n, g.score(i)])?;
    }
    for e in &g.events {
        t.execute("INSERT INTO score_event(match_id,player_id,delta,score_before,score_after,created_at) VALUES(?1,?2,?3,?4,?5,?6)",
            params![id, e.player as i64, e.delta, e.before, e.after, e.at])?;
    }
    t.commit()
}

pub fn load(c: &Connection) -> Result<Option<Game>> {
    let Some(id) = c.query_row("SELECT id FROM match WHERE status='active'", [], |r| r.get::<_, i64>(0)).optional()? else { return Ok(None) };
    let names = c.prepare("SELECT name FROM player WHERE match_id=?1 ORDER BY order_index")?
        .query_map([id], |r| r.get(0))?.collect::<Result<_>>()?;
    let events = c.prepare("SELECT player_id,delta,score_before,score_after,created_at FROM score_event WHERE match_id=?1 ORDER BY id")?
        .query_map([id], |r| Ok(Event { player: r.get::<_, i64>(0)? as usize, delta: r.get(1)?, before: r.get(2)?, after: r.get(3)?, at: r.get(4)? }))?
        .collect::<Result<_>>()?;
    Ok(Some(Game { names, events, allow_negative: false }))
}
