use super::db::Db;
use rusqlite::params;

pub fn counts(db: &Db, slug: &str) -> rusqlite::Result<Vec<(String, i64)>> {
    db.with(|conn| {
        let mut stmt =
            conn.prepare("SELECT emoji, COUNT(*) FROM reactions WHERE slug = ?1 GROUP BY emoji")?;
        let rows = stmt.query_map(params![slug], |row| Ok((row.get(0)?, row.get(1)?)))?;
        rows.collect()
    })
}

pub fn reacted(db: &Db, slug: &str, visitor: &str) -> rusqlite::Result<Vec<String>> {
    db.with(|conn| {
        let mut stmt =
            conn.prepare("SELECT emoji FROM reactions WHERE slug = ?1 AND visitor_id = ?2")?;
        let rows = stmt.query_map(params![slug, visitor], |row| row.get(0))?;
        rows.collect()
    })
}

pub fn toggle(
    db: &Db,
    slug: &str,
    emoji: &str,
    visitor: &str,
    now: i64,
) -> rusqlite::Result<(bool, i64)> {
    db.with(|conn| {
        let deleted = conn.execute(
            "DELETE FROM reactions WHERE slug = ?1 AND emoji = ?2 AND visitor_id = ?3",
            params![slug, emoji, visitor],
        )?;
        let reacted = if deleted == 0 {
            conn.execute(
                "INSERT INTO reactions (slug, emoji, visitor_id, created_at) VALUES (?1, ?2, ?3, ?4)",
                params![slug, emoji, visitor, now],
            )?;
            true
        } else {
            false
        };
        let count = conn.query_row(
            "SELECT COUNT(*) FROM reactions WHERE slug = ?1 AND emoji = ?2",
            params![slug, emoji],
            |row| row.get(0),
        )?;
        Ok((reacted, count))
    })
}
