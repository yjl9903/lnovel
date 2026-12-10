#![no_std]

mod api;
mod cache;
mod catalog;
mod home;
mod markdown;
mod urls;
mod volume;

use aidoku::{
    Chapter, FilterValue, Manga, MangaPageResult, Page, PageContent, Result, Source,
    alloc::{String, Vec, vec},
    imports::html::Html,
    prelude::*,
};

fn numeric_key(key: &str) -> Result<u64> {
    key.parse().map_err(|_| error!("书籍或章节 ID 无效"))
}

#[derive(Default)]
struct Lnovel {
    books: core::cell::RefCell<cache::Books>,
    volumes: core::cell::RefCell<cache::Volumes>,
}

impl Source for Lnovel {
    fn new() -> Self {
        Self::default()
    }

    fn get_search_manga_list(
        &self,
        query: Option<String>,
        page: i32,
        _: Vec<FilterValue>,
    ) -> Result<MangaPageResult> {
        Ok(catalog::search(
            self.books
                .borrow_mut()
                .load(aidoku::imports::std::current_date(), api::books)?,
            query.as_deref().unwrap_or_default(),
            page,
        ))
    }

    fn get_manga_update(
        &self,
        mut manga: Manga,
        needs_details: bool,
        needs_chapters: bool,
    ) -> Result<Manga> {
        if !needs_details && !needs_chapters {
            return Ok(manga);
        }
        let nid = numeric_key(&manga.key)?;
        let now = aidoku::imports::std::current_date();
        let mut volumes = self.volumes.borrow_mut();
        let pending = volumes.take_refs(nid, now);
        let refs = if needs_details {
            let novel = api::novel(nid)?;
            manga.copy_from(novel.book.into());
            manga.tags = Some(novel.labels);
            manga.description = Html::parse(novel.description)?
                .select_first("body")
                .and_then(|body| body.text());
            novel.volumes
        } else if let Some(refs) = pending {
            refs
        } else {
            api::novel(nid)?.volumes
        };
        if needs_chapters {
            manga.chapters = Some(volumes.chapters(nid, refs, now, |vid| api::volume(nid, vid))?);
        } else {
            volumes.remember_refs(nid, now, refs);
        }
        Ok(manga)
    }

    fn get_page_list(&self, manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
        let nid = numeric_key(&manga.key)?;
        let cid = numeric_key(&chapter.key)?;
        let text = markdown::chapter(&api::chapter_html(nid, cid)?)?;
        Ok(vec![Page {
            content: PageContent::text(text),
            ..Default::default()
        }])
    }
}

register_source!(Lnovel, Home, ListingProvider);

#[cfg(test)]
#[path = "../test/source.rs"]
mod tests;
