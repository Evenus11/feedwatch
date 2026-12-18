use rusqlite::Connection;

pub struct Subscription {
    pub id: i64,
    pub url: String,
    pub title: String,
    pub added_at: String,
}

pub struct Article {
    pub id: i64,
    pub feed_id: i64,
    pub entry_id: String,
    pub title: String,
    pub url: String,
    pub summary: Option<String>,
    pub published_at: Option<String>,
    pub fetched_at: String,
    pub is_read: bool,
}

pub fn init() -> anyhow::Result<Connection> {
    let conn = Connection::open("feedwatch.db")?;
    conn.execute("PRAGMA foreign_keys = ON", [])?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS feeds(
        id INTEGER PRIMARY KEY,
        url TEXT NOT NULL UNIQUE,
        title TEXT NOT NULL,
        added_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP   
    )",
        [],
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS articles(
        id INTEGER NOT NULL PRIMARY KEY,
        feed_id INTEGER NOT NULL REFERENCES feeds(id),
        entry_id TEXT NOT NULL,
        title TEXT NOT NULL,
        url TEXT NOT NULL,
        summary TEXT,
        published_at TEXT,
        fetched_at TEXT NOT NULL,
        is_read INTEGER NOT NULL DEFAULT 0,
        UNIQUE( feed_id, entry_id)   
    )",
        [],
    )?;

    Ok(conn)
}

pub fn add_subscription(conn: &Connection, url: &str, title: &str) -> anyhow::Result<()> {
    conn.execute(
        "INSERT INTO feeds (url, title) VALUES (?1, ?2)",
        &[url, title],
    )?;
    Ok(())
}

pub fn list_subscriptions(conn: &Connection) -> anyhow::Result<Vec<Subscription>> {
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

    let subscriptions = rows.collect::<Result<Vec<Subscription>, rusqlite::Error>>()?;

    Ok(subscriptions)
}
