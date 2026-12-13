use rusqlite::Connection;

pub struct Subscription {
    pub id: i64,
    pub url: String,
    pub title: String,
    pub added_at: String,
}

pub fn init() -> anyhow::Result<Connection> {
    let conn = Connection::open("feedwatch.db")?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS feeds(
        id INTEGER PRIMARY KEY,
        url TEXT NOT NULL UNIQUE,
        title TEXT NOT NULL,
        added_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP   
    )",
        [],
    )?;

    Ok(conn)
}

pub fn add_feed(conn: &Connection, url: &str, title: &str) -> anyhow::Result<()> {
    conn.execute(
        "INSERT INTO feeds (url, title) VALUES (?1, ?2)",
        &[url, title],
    )?;
    Ok(())
}

pub fn list_feeds(conn: &Connection) -> anyhow::Result<Vec<Subscription>> {
    let mut stmt = conn.prepare(
        "SELECT id, url, title, added_at
            FROM feeds
            ORDER BY id",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(Subscription {
            id: row.get(0)?,
            url: row.get(1)?,
            title: row.get(2)?,
            added_at: row.get(3)?,
        })
    })?;

    let subscriptions = rows.collect::<Result<Vec<Subscription>,rusqlite::Error>>()?;
    
    Ok(subscriptions)
}
