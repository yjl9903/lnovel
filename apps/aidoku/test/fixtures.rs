use aidoku::{Result, alloc::Vec, prelude::bail};

use core::sync::atomic::{AtomicUsize, Ordering};
static DETAIL_REQUESTS: AtomicUsize = AtomicUsize::new(0);

pub(crate) fn detail_requests() -> usize {
    DETAIL_REQUESTS.load(Ordering::Relaxed)
}

pub(super) fn request(path: &str) -> Result<(i32, Vec<u8>)> {
    let data = match path {
        "home" => {
            r#"{"ok":true,"data":{"sections":[{"id":"featured","title":"首页推荐","items":[{"nid":12,"title":"书名","cover":"/bili/files/cover.jpg"}]},{"id":"strong","title":"强推榜","items":[{"nid":12,"title":"书名"}]},{"id":"new-picks","title":"新书精选","items":[{"nid":12,"title":"书名"}]}]}}"#
        }
        "wenku?sort=weekvote&page=1" => {
            r#"{"ok":true,"data":{"items":[{"nid":12,"title":"周推荐作品"}],"pagination":{"current":1,"total":2}}}"#
        }
        "wenku?sort=lastupdate&page=2" => {
            r#"{"ok":true,"data":{"items":[{"nid":12,"title":"最近更新作品"}],"pagination":{"current":2,"total":2}}}"#
        }
        "novels" => {
            r#"{"ok":true,"data":[{"nid":12,"name":"书名","authors":[{"name":"笔名","position":"author"}]}]}"#
        }
        "novel/12" => {
            DETAIL_REQUESTS.fetch_add(1, Ordering::Relaxed);
            r#"{"ok":true,"data":{"nid":12,"name":"书名","authors":[{"name":"笔名","position":"author"},{"name":"画师","position":"illustrator"}],"labels":["幻想"],"description":"简介<br>第二行","volumes":[{"vid":7,"title":"书名 9","volume":"9"}]}}"#
        }
        "novel/13" => {
            r#"{"ok":true,"data":{"nid":13,"name":"败北女角太多了！","authors":[],"labels":[],"description":"","volumes":[{"vid":20,"title":"败北女角太多了！ 9","volume":""},{"vid":30,"title":"败北女角太多了！ 短篇集"},{"vid":40,"title":"完整版标题","volume":"特装版"}]}}"#
        }
        "novel/12/vol/7" => {
            r#"{"ok":true,"data":{"nid":12,"vid":7,"done":false,"chapters":[{"nid":12,"vid":7,"cid":42,"title":"序章"}]}}"#
        }
        "novel/12/chapter/42" => {
            r#"{"ok":true,"data":{"nid":12,"cid":42,"content":"<p>正文</p>"}}"#
        }
        "novel/12/chapter/43" => r#"{"ok":false,"message":"章节不可用"}"#,
        "novel/12/chapter/44" => {
            r#"{"ok":true,"data":{"nid":13,"cid":44,"content":"<p>其他书</p>"}}"#
        }
        _ => bail!("意外请求 {path}"),
    };
    Ok((200, data.as_bytes().to_vec()))
}
