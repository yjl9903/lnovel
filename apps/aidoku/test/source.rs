use crate::{
    Lnovel,
    api::{Author, Book, ChapterRef, Volume, VolumeRef},
    catalog::{chapters, search},
    markdown,
};
use aidoku::{
    Chapter, PageContent, Source,
    alloc::{Vec, rc::Rc, vec},
    prelude::format,
};
use aidoku_test::aidoku_test;

fn book(nid: u64) -> Book {
    Book {
        nid,
        name: format!("小说 {nid}"),
        cover: None,
        authors: vec![Author {
            name: "Writer".into(),
            position: "author".into(),
        }],
    }
}

#[aidoku_test]
fn search_and_pagination() {
    let books: Vec<_> = (1..=41).map(book).collect();
    let first = search(&books, " WRITER ", 1);
    assert_eq!(first.entries.len(), 40);
    assert!(first.has_next_page);
    let last = search(&books, "小说", 2);
    assert_eq!(last.entries[0].key, "41");
    assert!(!last.has_next_page);
    assert!(search(&books, "缺失", 1).entries.is_empty());
}

fn volume(vid: u64) -> Volume {
    Volume {
        done: true,
        nid: 1,
        vid,
        chapters: (0..2)
            .map(|i| ChapterRef {
                nid: 1,
                vid,
                cid: vid + i,
                title: format!("第{}章", i + 1),
            })
            .collect(),
    }
}

fn volumes() -> Vec<VolumeRef> {
    vec![
        VolumeRef {
            vid: 20,
            title: "上卷".into(),
            volume: None,
        },
        VolumeRef {
            vid: 30,
            title: "下卷".into(),
            volume: None,
        },
    ]
}

#[aidoku_test]
fn multi_volume_reading_order() {
    let items = chapters(1, volumes(), |vid| Ok(Rc::new(volume(vid)))).unwrap();
    let keys: Vec<_> = items.iter().map(|item| item.key.as_str()).collect();
    assert_eq!(keys, ["31", "30", "21", "20"]);
    assert_eq!(items[1].title.as_deref(), Some("下卷 · 第1章"));
    assert_eq!(items[1].volume_number, None);
}

#[aidoku_test]
fn rejects_inconsistent_catalog() {
    assert!(chapters(2, volumes(), |vid| Ok(Rc::new(volume(vid)))).is_err());
    assert!(
        chapters(1, volumes(), |vid| {
            let mut v = volume(vid);
            v.chapters[1].cid = v.chapters[0].cid;
            Ok(Rc::new(v))
        })
        .is_err()
    );
}

#[aidoku_test]
fn mixed_text_and_image() {
    let text = markdown::chapter(r#"<p>开头 &amp; <ruby>字<rp>(</rp><rt>zì</rt><rp>)</rp></ruby></p><img src="https://old.example/bili/img3/a(1).jpg" alt="插图"><p>第一行<br>第二行</p><script>ignore()</script>"#).unwrap();
    assert_eq!(
        text,
        "开头 & 字（zì）\n\n![插图](https://lnovel.animes.garden/bili/img3/a%281%29.jpg)\n\n第一行  \n第二行"
    );
    assert!(markdown::chapter("<p> </p>").is_err());
    assert!(
        markdown::chapter("<img src='/bili/files/a.jpg'>")
            .unwrap()
            .starts_with("![](")
    );
}

#[aidoku_test]
fn read_from_search_result() {
    let initial = crate::api::detail_requests();
    let source = Lnovel::new();
    let mut results = source
        .get_search_manga_list(Some("笔名".into()), 1, vec![])
        .unwrap();
    let book = source
        .get_manga_update(results.entries.pop().unwrap(), true, false)
        .unwrap();
    assert_eq!(book.title, "书名");
    assert_eq!(book.authors.as_deref().unwrap(), ["笔名"]);
    assert_eq!(book.artists.as_deref().unwrap(), ["画师"]);
    assert!(book.description.as_deref().unwrap().contains("第二行"));
    assert!(book.chapters.is_none());
    let mut book = source.get_manga_update(book, false, true).unwrap();
    assert_eq!(crate::api::detail_requests() - initial, 1);
    source.get_manga_update(book.clone(), false, true).unwrap();
    assert_eq!(crate::api::detail_requests() - initial, 2);
    let item = book.chapters.take().unwrap().pop().unwrap();
    assert_eq!(item.key, "42");
    assert_eq!(item.title.as_deref(), Some("第 9 卷 · 序章"));
    assert_eq!((item.volume_number, item.chapter_number), (None, None));
    let pages = source.get_page_list(book.clone(), item).unwrap();
    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].content, PageContent::text("正文"));
    for key in ["43", "44"] {
        assert!(
            source
                .get_page_list(
                    book.clone(),
                    Chapter {
                        key: key.into(),
                        ..Default::default()
                    }
                )
                .is_err()
        );
    }
}

#[aidoku_test]
fn opens_home_recommendations() {
    use aidoku::{Home, HomeComponentValue, LinkValue};
    let source = Lnovel::new();
    let home = source.get_home().unwrap();
    assert_eq!(home.components.len(), 3);
    let HomeComponentValue::BigScroller { entries, .. } = &home.components[0].value else {
        panic!()
    };
    assert_eq!(
        entries[0].cover.as_deref(),
        Some("https://lnovel.animes.garden/bili/files/cover.jpg")
    );
    let HomeComponentValue::MangaList {
        ranking: true,
        entries,
        ..
    } = &home.components[1].value
    else {
        panic!()
    };
    let Some(LinkValue::Manga(book)) = &entries[0].value else {
        panic!()
    };
    assert_eq!(
        source
            .get_manga_update(book.clone(), true, false)
            .unwrap()
            .key,
        "12"
    );
    assert!(matches!(
        home.components[2].value,
        HomeComponentValue::Scroller { .. }
    ));
}

#[aidoku_test]
fn browses_existing_lists_and_legacy_home() {
    use aidoku::{HomeComponentValue, Listing, ListingProvider};
    let source = Lnovel::new();
    let home = source.home_layout(None).unwrap();
    let HomeComponentValue::Scroller {
        entries,
        listing: Some(weekly),
    } = &home.components[0].value
    else {
        panic!()
    };
    assert_eq!(entries[0].title, "周推荐作品");
    assert!(
        source
            .get_manga_list(weekly.clone(), 1)
            .unwrap()
            .has_next_page
    );
    let last = source
        .get_manga_list(
            Listing {
                id: "lastupdate".into(),
                ..Default::default()
            },
            2,
        )
        .unwrap();
    assert!(!last.has_next_page);
    assert_eq!(last.entries[0].title, "最近更新作品");
}

#[aidoku_test]
fn caches_search_across_queries_pages_and_source_instances() {
    use crate::cache::Books;
    use aidoku::prelude::error;
    let mut cache = Books::default();
    let books = cache
        .load(1000, || Ok((1..=41).map(book).collect()))
        .unwrap();
    assert_eq!(search(books, "writer", 1).entries.len(), 40);
    let books = cache.load(1001, || panic!("unexpected request")).unwrap();
    assert_eq!(search(books, "小说", 2).entries[0].key, "41");

    let mut reopened = Books::default();
    assert_eq!(
        reopened
            .load(4599, || panic!("unexpected request"))
            .unwrap()
            .len(),
        41
    );
    assert_eq!(
        reopened
            .load(4600, || Err(error!("offline")))
            .unwrap()
            .len(),
        41
    );
    assert_eq!(
        reopened
            .load(4659, || panic!("unexpected retry"))
            .unwrap()
            .len(),
        41
    );
    assert_eq!(
        reopened.load(4660, || Ok(vec![book(42)])).unwrap()[0].nid,
        42
    );
    assert_eq!(
        Books::default()
            .load(4661, || panic!("unexpected request"))
            .unwrap()[0]
            .nid,
        42
    );
}

#[aidoku_test]
fn refreshes_latest_and_incomplete_volumes() {
    use crate::cache::Volumes;
    let mut cache = Volumes::default();
    let mut requests = Vec::new();
    for (now, complete, expected) in [
        (100, false, vec![20, 30]),
        (101, true, vec![20, 30]),
        (102, true, vec![30]),
        (3701, true, vec![20, 30]),
    ] {
        requests.clear();
        let chapters = cache
            .chapters(1, volumes(), now, |vid| {
                requests.push(vid);
                let mut v = volume(vid);
                v.done = complete;
                Ok(v)
            })
            .unwrap();
        assert_eq!(requests, expected);
        assert_eq!(chapters.len(), 4);
        assert_eq!(chapters[0].key, "31");
    }
    let mut requests = Vec::new();
    assert!(
        cache
            .chapters(2, volumes(), 3702, |vid| {
                requests.push(vid);
                Ok(volume(vid))
            })
            .is_err()
    );
    assert_eq!(requests, [20]);
}

#[aidoku_test]
fn detail_volume_refs_are_short_lived_and_single_use() {
    use crate::cache::Volumes;
    let mut cache = Volumes::default();
    cache.remember_refs(1, 100, volumes());
    assert_eq!(cache.take_refs(1, 129).unwrap()[0].vid, 20);
    assert!(cache.take_refs(1, 129).is_none());
    cache.remember_refs(1, 100, volumes());
    assert!(cache.take_refs(1, 130).is_none());
    cache.remember_refs(1, 100, volumes());
    assert!(cache.take_refs(2, 101).is_none());
    cache.remember_refs(1, 100, vec![]);
    assert!(cache.take_refs(1, 101).is_none());
}

#[aidoku_test]
fn broken_images_preserve_text_and_valid_illustrations() {
    let text = markdown::chapter(r#"<p>开头</p><img src="bad"><p>结尾</p><img data-src="about:blank" data-original="//img3.readpai.com/art.jpg" src="stub"><img data-src="bad" src="//cdn.example.org/final.jpg">"#).unwrap();
    assert_eq!(
        text,
        "开头\n\n结尾\n\n![](https://lnovel.animes.garden/bili/img3/art.jpg)\n\n![](https://cdn.example.org/final.jpg)"
    );
    assert!(markdown::chapter("<img src='bad'>").is_err());
}

#[aidoku_test]
fn labels_numbered_volumes_and_special_editions() {
    let refs = crate::api::novel(13).unwrap().volumes;
    let chapters = chapters(13, refs, |vid| {
        Ok(Rc::new(Volume {
            nid: 13,
            vid,
            done: true,
            chapters: vec![ChapterRef {
                nid: 13,
                vid,
                cid: vid + 1,
                title: "卷末短篇 追忆".into(),
            }],
        }))
    })
    .unwrap();
    let rows: Vec<_> = chapters
        .iter()
        .map(|c| (c.title.as_deref().unwrap(), c.volume_number))
        .collect();
    assert_eq!(
        rows,
        [
            ("特装版 · 卷末短篇 追忆", None),
            ("短篇集 · 卷末短篇 追忆", None),
            ("第 9 卷 · 卷末短篇 追忆", None),
        ]
    );
    for (label, expected) in [
        ("第九卷", Some(9.0)),
        ("第 十二 卷", Some(12.0)),
        ("第二十一卷", Some(21.0)),
        ("第１０．５卷", Some(10.5)),
        ("第3卷 特装版", None),
        ("10周年短篇集", None),
        ("〈下〉", None),
    ] {
        assert_eq!(crate::volume::number(label), expected, "{label}");
    }
}

#[aidoku_test]
fn adjacent_chapters_are_distinct_for_reader_navigation() {
    // Local 妹妹人生 fixtures: the upper volume's afterword links to the lower
    // volume's illustrations, before chapter "26" (whose cid is smaller).
    let make_refs = |labels: [&str; 2]| {
        [52748, 52758]
            .into_iter()
            .zip(labels)
            .map(|(vid, title)| VolumeRef {
                vid,
                title: title.into(),
                volume: None,
            })
            .collect()
    };
    for labels in [
        ["〈上〉", "〈下〉"],
        ["第九卷", "第十卷"],
        ["第九卷", "第九卷"],
    ] {
        let entries = chapters(1410, make_refs(labels), |vid| {
            let rows = if vid == 52748 {
                [(52756, "25"), (52757, "后记")]
            } else {
                [(121899, "插图"), (52759, "26")]
            };
            Ok(Rc::new(Volume {
                nid: 1410,
                vid,
                done: true,
                chapters: rows
                    .into_iter()
                    .map(|(cid, title)| ChapterRef {
                        nid: 1410,
                        vid,
                        cid,
                        title: title.into(),
                    })
                    .collect(),
            }))
        })
        .unwrap();
        let order: Vec<_> = entries.iter().rev().map(|c| c.key.as_str()).collect();
        assert_eq!(order, ["52756", "52757", "121899", "52759"]);
        for pair in entries.windows(2) {
            let numbers = |c: &Chapter| (c.volume_number, c.chapter_number);
            assert!(
                numbers(&pair[0]) != numbers(&pair[1])
                    || (numbers(&pair[0]) == (None, None) && pair[0].title != pair[1].title)
            );
        }
    }
}

#[aidoku_test]
fn notebook_scroll_targets_match_the_complete_volume() {
    let entries = [
        (346836, "插图"),
        (346837, "第一章"),
        (346838, "第二章"),
        (346839, "第三章"),
        (346840, "第四章"),
        (346841, "閒話"),
        (346921, "第五章"),
        (347014, "第六章"),
        (347143, "第七章"),
        (347243, "閑話二"),
        (347258, "尾聲"),
        (347259, "後記"),
    ];
    let out = chapters(
        5562,
        vec![VolumeRef {
            vid: 346835,
            title: "1".into(),
            volume: None,
        }],
        |vid| {
            Ok(Rc::new(Volume {
                nid: 5562,
                vid,
                done: true,
                chapters: entries
                    .iter()
                    .map(|&(cid, title)| ChapterRef {
                        nid: 5562,
                        vid,
                        cid,
                        title: title.into(),
                    })
                    .collect(),
            }))
        },
    )
    .unwrap();
    assert_eq!(out.len(), entries.len());
    for (index, chapter) in out.iter().rev().enumerate() {
        assert_eq!(chapter.key, format!("{}", entries[index].0));
        assert_eq!(
            (chapter.volume_number, chapter.chapter_number),
            (None, None)
        );
        assert_eq!(
            chapter.title.as_ref().unwrap(),
            &format!("第 1 卷 · {}", entries[index].1)
        );
    }
}

// Original catalog order for nid 5605. The second volume restarts its printed
// numbering; both volumes contain independent entries with identical titles.
#[aidoku_test]
fn classroom_reader_shows_the_original_names_in_reading_order() {
    let volumes = [(350686, "1"), (350735, "2")];
    let first = [
        (350687, "插图"),
        (350688, "序章"),
        (350689, "第一章"),
        (350690, "第二章"),
        (350691, "第三章"),
        (350692, "第四章"),
        (350693, "第五章"),
        (350733, "尾声"),
        (350734, "后记"),
    ];
    let second = [
        (350736, "插图"),
        (351570, "序章"),
        (351571, "第一章"),
        (351946, "第二章"),
    ];
    let refs = volumes
        .into_iter()
        .map(|(vid, label)| VolumeRef {
            vid,
            title: label.into(),
            volume: None,
        })
        .collect();
    let source = chapters(5605, refs, |vid| {
        let rows = if vid == 350686 {
            &first[..]
        } else {
            &second[..]
        };
        Ok(Rc::new(Volume {
            nid: 5605,
            vid,
            done: true,
            chapters: rows
                .iter()
                .map(|&(cid, title)| ChapterRef {
                    nid: 5605,
                    vid,
                    cid,
                    title: title.into(),
                })
                .collect(),
        }))
    })
    .unwrap();
    let expected: Vec<_> = first
        .iter()
        .chain(&second)
        .map(|(cid, _)| format!("{cid}"))
        .collect();
    let reading: Vec<_> = source
        .iter()
        .rev()
        .map(|chapter| chapter.key.clone())
        .collect();
    assert_eq!(reading, expected);
    for (chapter, (volume, (_, name))) in source.iter().rev().zip(
        first
            .iter()
            .map(|row| (1, row))
            .chain(second.iter().map(|row| (2, row))),
    ) {
        assert_eq!(
            (chapter.volume_number, chapter.chapter_number),
            (None, None)
        );
        assert_eq!(
            chapter.title.as_ref().unwrap(),
            &format!("第 {volume} 卷 · {name}")
        );
    }
}

#[aidoku_test]
fn repeated_interlude_titles_remain_distinct() {
    let entries = chapters(1, volumes(), |vid| {
        let mut v = volume(vid);
        for chapter in &mut v.chapters {
            chapter.title = "幕间".into();
        }
        Ok(Rc::new(v))
    })
    .unwrap();
    let names: Vec<_> = entries
        .iter()
        .rev()
        .map(|c| c.title.as_deref().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "上卷 · 幕间",
            "上卷 · 幕间（同名篇 2）",
            "下卷 · 幕间",
            "下卷 · 幕间（同名篇 2）"
        ]
    );
}
