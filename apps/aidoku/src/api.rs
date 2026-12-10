#[cfg(not(test))]
use crate::urls::ORIGIN;
use aidoku::{
    Result,
    alloc::{String, Vec},
    prelude::*,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

#[derive(Deserialize)]
struct Envelope<T> {
    ok: bool,
    data: Option<T>,
}

#[cfg(test)]
#[path = "../test/fixtures.rs"]
mod fixtures;
#[cfg(test)]
pub(super) use fixtures::detail_requests;
#[cfg(test)]
use fixtures::request;

#[cfg(not(test))]
fn request(path: &str) -> Result<(i32, Vec<u8>)> {
    use aidoku::imports::net::Request;
    let response = Request::get(format!("{ORIGIN}/api/bili/{path}"))?
        .header("Accept", "application/json")
        .timeout(35.0)
        .send()?;
    Ok((response.status_code(), response.get_data()?))
}

fn decode<T: DeserializeOwned>((status, bytes): (i32, Vec<u8>)) -> Result<T> {
    if !(200..300).contains(&status) {
        bail!("lnovel 请求失败（HTTP {status}）");
    }
    let envelope: Envelope<T> = serde_json::from_slice(&bytes)?;
    envelope
        .data
        .filter(|_| envelope.ok)
        .ok_or_else(|| error!("lnovel 返回了无效数据"))
}

fn get<T: DeserializeOwned>(path: &str) -> Result<T> {
    decode(request(path)?)
}

#[derive(Deserialize)]
pub(super) struct Recommendation {
    pub nid: u64,
    pub title: String,
    pub cover: Option<String>,
    pub author: Option<String>,
    pub description: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct HomeSection {
    pub id: String,
    pub title: String,
    pub items: Vec<Recommendation>,
}

pub(super) fn home_sections() -> Result<Option<Vec<HomeSection>>> {
    #[derive(Deserialize)]
    struct HomePage {
        sections: Vec<HomeSection>,
    }
    let response = request("home")?;
    if response.0 == 404 {
        return Ok(None);
    }
    Ok(Some(decode::<HomePage>(response)?.sections))
}

#[derive(Deserialize)]
pub(super) struct WenkuPage {
    pub items: Vec<Recommendation>,
    pub pagination: Pagination,
}

#[derive(Deserialize)]
pub(super) struct Pagination {
    pub current: i32,
    pub total: Option<i32>,
}

pub(super) fn wenku(sort: &str, page: i32) -> Result<WenkuPage> {
    get(&format!("wenku?sort={sort}&page={page}"))
}

#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Author {
    pub(super) name: String,
    pub(super) position: String,
}

#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Book {
    pub(super) nid: u64,
    pub(super) name: String,
    pub(super) cover: Option<String>,
    pub(super) authors: Vec<Author>,
}

#[derive(Deserialize)]
pub(super) struct Novel {
    #[serde(flatten)]
    pub(super) book: Book,
    pub(super) labels: Vec<String>,
    pub(super) description: String,
    pub(super) volumes: Vec<VolumeRef>,
}

#[derive(Deserialize)]
pub(super) struct VolumeRef {
    pub(super) volume: Option<String>,
    pub(super) vid: u64,
    pub(super) title: String,
}

#[derive(Deserialize)]
pub(super) struct Volume {
    #[serde(default)]
    pub(super) done: bool,
    pub(super) nid: u64,
    pub(super) vid: u64,
    pub(super) chapters: Vec<ChapterRef>,
}

#[derive(Deserialize)]
pub(super) struct ChapterRef {
    pub(super) nid: u64,
    pub(super) vid: u64,
    pub(super) cid: u64,
    pub(super) title: String,
}

#[derive(Deserialize)]
struct Body {
    nid: u64,
    cid: u64,
    content: String,
}

pub(super) fn books() -> Result<Vec<Book>> {
    get("novels")
}

pub(super) fn novel(nid: u64) -> Result<Novel> {
    let mut novel: Novel = get(&format!("novel/{nid}"))?;
    if novel.book.nid != nid {
        bail!("小说 ID 与请求不匹配");
    }
    // The catalog-page fallback only supplies a full title. Remove the known
    // work name before interpreting the remaining text as a volume label.
    let name = novel.book.name.trim();
    for reference in &mut novel.volumes {
        if let Some(short) = reference.title.trim().strip_prefix(name)
            && (short.is_empty() || short.starts_with(char::is_whitespace))
        {
            reference.title = short.trim().into();
        }
    }
    Ok(novel)
}

pub(super) fn volume(nid: u64, vid: u64) -> Result<Volume> {
    get(&format!("novel/{nid}/vol/{vid}"))
}

pub(super) fn chapter_html(nid: u64, cid: u64) -> Result<String> {
    let body: Body = get(&format!("novel/{nid}/chapter/{cid}"))?;
    if (body.nid, body.cid) != (nid, cid) {
        bail!("章节 ID 与请求不匹配");
    }
    Ok(body.content)
}
