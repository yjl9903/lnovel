import type { BilinovelFetch } from './types.js';

import { createDocument } from './utils.js';
import { BilinovelError, BilinovelErrorCode } from './error.js';

export interface HomeNovelItem {
  nid: number;
  title: string;
  cover?: string;
  author?: string;
  description?: string;
}

export interface HomeSection {
  id: string;
  title: string;
  items: HomeNovelItem[];
}

function novelId(href: string | null | undefined) {
  const match = href?.match(/^(?:https?:\/\/www\.linovelib\.com)?\/novel\/(\d+)\.html(?:[?#].*)?$/);
  return match ? Number(match[1]) : undefined;
}

export async function fetchHomePage(fetch: BilinovelFetch): Promise<{ sections: HomeSection[] }> {
  const document = createDocument(await fetch('/', { selector: '.wrap' }));
  // The carousel metadata and its covers are in separate containers. Rank rows
  // also reuse covers elsewhere on the page. Join by novel ID, never position.
  const covers = new Map<number, string>();
  for (const image of document.querySelectorAll('a[href] img, [data-url] img')) {
    const link = image.closest('[data-url], a[href]');
    const nid = novelId(link?.getAttribute('data-url') ?? link?.getAttribute('href'));
    const src = image.getAttribute('data-original') || image.getAttribute('src');
    if (nid && src && !src.includes('book-cover-no.svg')) covers.set(nid, src);
  }

  const sections: HomeSection[] = [];
  function add(id: string, title: string, rows: Iterable<Element>) {
    const items = new Map<number, HomeNovelItem>();
    for (const row of rows) {
      for (const link of row.querySelectorAll('a[href]')) {
        const nid = novelId(link.getAttribute('href'));
        const name = link.textContent?.trim() || link.getAttribute('title')?.trim();
        if (!nid || !name || items.has(nid)) continue;
        items.set(nid, {
          nid,
          title: name,
          cover: covers.get(nid),
          author: row
            .querySelector('.author a, .author2, a.author, span.author, .author-text')
            ?.textContent?.trim(),
          description: row.querySelector('.info, .intr-text')?.textContent?.trim()
        });
        break;
      }
    }
    if (items.size) sections.push({ id, title, items: [...items.values()] });
  }

  add('featured', '首页推荐', document.querySelectorAll('#index_tpic_binfo .index_tpic_info'));
  const blocks = new Map<string, Element>();
  for (const heading of document.querySelectorAll('.top-title > .title')) {
    const block = heading.parentElement?.parentElement;
    if (block) blocks.set(heading.textContent.trim(), block);
  }
  const rows = (title: string, selector: string) =>
    blocks.get(title)?.querySelectorAll(selector) ?? [];
  add('strong', '强推榜', rows('强推榜', '.lists li'));
  add('new-picks', '新书精选', rows('新书精选', '.mind-book'));
  add('new-rank', '新书榜', rows('新书榜', '.lists li'));
  add('popular', '热门小说', rows('热门小说', '.itemInfo'));
  add('completed', '完本推荐', [
    ...document.querySelectorAll('.livelybox p'),
    ...rows('完本推荐', '.mind-book, .link p')
  ]);
  add('classics', '经典完本', rows('经典完本', '.itemInfo'));
  add('hot-rank', '热点榜', rows('热点榜', '.lists li'));
  add('updates', '最近更新', document.querySelectorAll('.new_chapter .main_con li'));
  if (!sections.length)
    throw new BilinovelError('/', BilinovelErrorCode.empty, '未找到首页推荐栏目');
  return { sections };
}
