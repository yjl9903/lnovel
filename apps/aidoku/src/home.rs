use crate::{
    Lnovel, api,
    urls::{ORIGIN, image_url},
};
use aidoku::{
    Home, HomeComponent, HomeComponentValue, HomeLayout, Link, Listing, ListingProvider, Manga,
    MangaPageResult, Result,
    alloc::{Vec, string::ToString, vec},
    prelude::*,
};

impl From<api::Recommendation> for Manga {
    fn from(item: api::Recommendation) -> Self {
        Self {
            key: item.nid.to_string(),
            title: item.title,
            cover: item.cover.as_deref().and_then(image_url),
            url: Some(format!("{ORIGIN}/bili/novel/{}", item.nid)),
            authors: item.author.map(|name| vec![name]),
            description: item.description,
            ..Default::default()
        }
    }
}

fn listing(id: &str, name: &str) -> Listing {
    Listing {
        id: id.into(),
        name: name.into(),
        ..Default::default()
    }
}

impl ListingProvider for Lnovel {
    fn get_manga_list(&self, listing: Listing, page: i32) -> Result<MangaPageResult> {
        if !matches!(
            listing.id.as_str(),
            "weekvote" | "weekvisit" | "lastupdate" | "postdate"
        ) || page < 1
        {
            bail!("无效的书单或页码");
        }
        let result = api::wenku(&listing.id, page)?;
        let has_next_page = !result.items.is_empty()
            && result.pagination.current == page
            && result.pagination.total.is_some_and(|total| page < total);
        Ok(MangaPageResult {
            entries: result.items.into_iter().map(Manga::from).collect(),
            has_next_page,
        })
    }
}

fn component(section: api::HomeSection) -> HomeComponent {
    let books = section.items.into_iter().map(Manga::from);
    let value = match section.id.as_str() {
        "featured" => HomeComponentValue::BigScroller {
            entries: books.collect(),
            auto_scroll_interval: Some(6.0),
        },
        "strong" | "new-rank" | "hot-rank" | "updates" => HomeComponentValue::MangaList {
            ranking: section.id != "updates",
            page_size: Some(5),
            entries: books.map(Link::from).collect(),
            listing: (section.id == "updates").then(|| listing("lastupdate", "最近更新")),
        },
        _ => HomeComponentValue::Scroller {
            entries: books.map(Link::from).collect(),
            listing: None,
        },
    };
    HomeComponent {
        title: Some(section.title),
        value,
        ..Default::default()
    }
}

impl Home for Lnovel {
    fn get_home(&self) -> Result<HomeLayout> {
        self.home_layout(api::home_sections()?)
    }
}

impl Lnovel {
    pub(super) fn home_layout(
        &self,
        sections: Option<Vec<api::HomeSection>>,
    ) -> Result<HomeLayout> {
        if let Some(sections) = sections {
            return Ok(HomeLayout {
                components: sections
                    .into_iter()
                    .filter(|s| !s.items.is_empty())
                    .map(component)
                    .collect(),
            });
        }
        // Older servers already expose weekly recommendations through the catalog API.
        let weekly = listing("weekvote", "周推荐");
        let entries = self.get_manga_list(weekly.clone(), 1)?.entries;
        Ok(HomeLayout {
            components: vec![HomeComponent {
                title: Some(weekly.name.clone()),
                value: HomeComponentValue::Scroller {
                    entries: entries.into_iter().map(Link::from).collect(),
                    listing: Some(weekly),
                },
                ..Default::default()
            }],
        })
    }
}
