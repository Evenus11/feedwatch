use rusqlite::Connection;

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
