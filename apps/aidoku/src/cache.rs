use crate::{
    api::{Book, Volume, VolumeRef},
    catalog,
};
use aidoku::{
    Chapter, Result,
    alloc::{Vec, collections::BTreeMap, rc::Rc},
    imports::defaults::{defaults_get, defaults_set_data},
};
use serde::{Deserialize, Serialize};

const BOOKS_KEY: &str = "lnovel.search-books.v1";
const HOUR: i64 = 3600;

fn fresh(saved: i64, now: i64, ttl: i64) -> bool {
    (0..ttl).contains(&now.saturating_sub(saved))
}

#[derive(Serialize, Deserialize)]
struct Snapshot {
    saved: i64,
    books: Vec<Book>,
}

#[derive(Default)]
pub(super) struct Books {
    snapshot: Option<Snapshot>,
    failed_at: Option<i64>,
}

impl Books {
    pub(super) fn load(
        &mut self,
        now: i64,
        fetch: impl FnOnce() -> Result<Vec<Book>>,
    ) -> Result<&[Book]> {
        if self.snapshot.is_none() {
            self.snapshot = defaults_get(BOOKS_KEY);
        }
        let can_reuse = self.snapshot.as_ref().is_some_and(|s| {
            fresh(s.saved, now, HOUR) || self.failed_at.is_some_and(|t| fresh(t, now, 60))
        });
        if !can_reuse {
            match fetch() {
                Ok(books) => {
                    let updated = Snapshot { saved: now, books };
                    defaults_set_data(BOOKS_KEY, &updated);
                    self.snapshot = Some(updated);
                    self.failed_at = None;
                }
                Err(_) if self.snapshot.is_some() => self.failed_at = Some(now),
                Err(error) => return Err(error),
            }
        }
        Ok(&self
            .snapshot
            .as_ref()
            .expect("successful load has a snapshot")
            .books)
    }
}

// Only the active book's completed, earlier volumes are reusable. The newest
// volume and volumes still being scraped must reflect each directory refresh.
#[derive(Default)]
pub(super) struct Volumes {
    pending: Option<(u64, i64, Vec<VolumeRef>)>,
    nid: Option<u64>,
    entries: BTreeMap<u64, (i64, Rc<Volume>)>,
}

impl Volumes {
    pub(super) fn remember_refs(&mut self, nid: u64, now: i64, refs: Vec<VolumeRef>) {
        self.pending = (!refs.is_empty()).then_some((nid, now, refs));
    }

    pub(super) fn take_refs(&mut self, nid: u64, now: i64) -> Option<Vec<VolumeRef>> {
        self.pending
            .take()
            .filter(|(book, saved, _)| *book == nid && fresh(*saved, now, 30))
            .map(|(_, _, refs)| refs)
    }

    pub(super) fn chapters(
        &mut self,
        nid: u64,
        refs: Vec<VolumeRef>,
        now: i64,
        mut fetch: impl FnMut(u64) -> Result<Volume>,
    ) -> Result<Vec<Chapter>> {
        let newest = refs.last().map(|v| v.vid);
        let mut next = BTreeMap::new();
        let chapters = catalog::chapters(nid, refs, |vid| {
            let reusable = Some(vid) != newest;
            let hit = self
                .entries
                .get(&vid)
                .filter(|(saved, _)| reusable && self.nid == Some(nid) && fresh(*saved, now, HOUR));
            let (saved, volume) = match hit {
                Some(entry) => entry.clone(),
                None => (now, Rc::new(fetch(vid)?)),
            };
            if reusable && volume.done && !volume.chapters.is_empty() {
                next.insert(vid, (saved, volume.clone()));
            }
            Ok(volume)
        })?;
        self.nid = Some(nid);
        self.entries = next;
        Ok(chapters)
    }
}
