use crate::{
    api::{Book, Volume, VolumeRef},
    urls::{ORIGIN, image_url},
};
use aidoku::{
    Chapter, Manga, MangaPageResult, Result,
    alloc::{
        String, Vec,
        collections::{BTreeMap, BTreeSet},
        rc::Rc,
        string::ToString,
    },
    prelude::*,
};

impl From<Book> for Manga {
    fn from(book: Book) -> Self {
        let mut authors = Vec::new();
        let mut artists = Vec::new();
        for author in book.authors {
            if author.position == "illustrator" {
                artists.push(author.name);
            } else {
                authors.push(author.name);
            }
        }
        Manga {
            key: book.nid.to_string(),
            url: Some(format!("{ORIGIN}/bili/novel/{}", book.nid)),
            title: book.name,
            cover: book.cover.as_deref().and_then(image_url),
            artists: Some(artists),
            authors: Some(authors),
            ..Default::default()
        }
    }
}

pub(super) fn search(books: &[Book], query: &str, page: i32) -> MangaPageResult {
    const PAGE_SIZE: usize = 40;
    let query = query.trim().to_lowercase();
    let offset = (page.saturating_sub(1).max(0) as usize).saturating_mul(PAGE_SIZE);
    let mut matches = books
        .iter()
        .filter(|book| {
            query.is_empty()
                || book.name.to_lowercase().contains(&query)
                || book
                    .authors
                    .iter()
                    .any(|a| a.name.to_lowercase().contains(&query))
        })
        .skip(offset);
    let entries = matches
        .by_ref()
        .take(PAGE_SIZE)
        .cloned()
        .map(Manga::from)
        .collect();
    MangaPageResult {
        entries,
        has_next_page: matches.next().is_some(),
    }
}

// With both numeric fields absent, Aidoku uses the title for display and
// duplicate detection. Disambiguate genuinely identical titles within a book.
fn distinct_title(title: String, used: &mut BTreeMap<String, usize>) -> String {
    let mut candidate = title.clone();
    while used.contains_key(&candidate) {
        let count = used.get_mut(&title).expect("base title already used");
        *count += 1;
        candidate = format!("{title}（同名篇 {}）", *count);
    }
    used.insert(candidate.clone(), 1);
    candidate
}

pub(super) fn chapters(
    nid: u64,
    volumes: Vec<VolumeRef>,
    mut fetch: impl FnMut(u64) -> Result<Rc<Volume>>,
) -> Result<Vec<Chapter>> {
    let mut chapters: Vec<Chapter> = Vec::new();
    let mut seen = BTreeSet::new();
    let mut used_titles = BTreeMap::new();
    for reference in volumes {
        let label = reference
            .volume
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(reference.title.trim());
        let volume_label = crate::volume::number(label).map(|n| format!("第 {n} 卷"));
        let prefix = volume_label.as_deref().unwrap_or(label);
        let volume = fetch(reference.vid)?;
        if volume.nid != nid || volume.vid != reference.vid {
            bail!("分卷与请求的书籍不匹配");
        }
        for chapter in &volume.chapters {
            if chapter.nid != nid || chapter.vid != reference.vid || !seen.insert(chapter.cid) {
                bail!("目录中存在重复或归属错误的章节");
            }
            let name = chapter.title.trim();
            let title = if name.is_empty() {
                format!("未命名篇目 {}", chapter.cid)
            } else {
                name.to_string()
            };
            let title = if prefix.is_empty() || title.starts_with(prefix) {
                title
            } else {
                format!("{prefix} · {title}")
            };
            chapters.push(Chapter {
                key: chapter.cid.to_string(),
                title: Some(distinct_title(title, &mut used_titles)),
                language: Some("zh".into()),
                ..Default::default()
            });
        }
    }
    // Aidoku expects the newest chapter first. The API supplies reading order.
    chapters.reverse();
    Ok(chapters)
}
