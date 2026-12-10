use feed_rs::model::Feed;
use feed_rs::parser::ParseFeedError;

pub fn fetch(url: &str) -> Result<String, reqwest::Error> {
    let response = reqwest::blocking::get(url)?;
    let response = response.error_for_status()?;
    response.text()
}

pub fn parse(feed: &str) -> Result<Feed, ParseFeedError> {
    feed_rs::parser::parse(feed.as_bytes())
}

pub fn retrieve(url: &str) -> anyhow::Result<Feed> {
    let content = fetch(url)?;
    let feed = parse(&content)?;
    Ok(feed)
}
