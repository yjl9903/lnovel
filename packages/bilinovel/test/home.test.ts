import { describe, expect, it, vi } from 'vitest';
import { fetchHomePage } from '../src/home';

describe('homepage recommendations', () => {
  it('joins carousel covers by novel id and preserves each shelf’s order', async () => {
    const fetch = vi.fn(
      async () => `
      <div id="index_tpic_tab"><a href="/novel/2.html"><img src="stub.svg" data-original="/files/two.jpg"></a>
        <a href="/novel/3.html"><img src="/files/three.jpg"></a></div>
      <div id="index_tpic_binfo">
        <div class="index_tpic_info"><h3><a href="/novel/3.html">书三</a></h3><div class="info">简介</div></div>
        <div class="index_tpic_info"><h3><a href="/novel/2.html">书二</a></h3></div></div>
      <div><div class="top-title"><div class="title">强推榜</div></div><div class="lists"><ul>
        <li><a class="author2" href="/authorarticle/a.html">作者</a><a href="/novel/2.html">书二</a></li>
        <li><a href="/novel/2.html">重复</a></li><li><a href="/novel/3/42.html">章节</a></li>
      </ul></div></div>
      <div><div class="top-title"><div class="title">新书精选</div></div>
        <div class="mind-book"><div class="bookname"><a href="/novel/4.html">书四</a></div></div></div>`
    );
    const { sections } = await fetchHomePage(fetch);
    expect(fetch).toHaveBeenCalledTimes(1);
    expect(sections.map((s) => [s.id, s.items.map((i) => i.nid)])).toEqual([
      ['featured', [3, 2]],
      ['strong', [2]],
      ['new-picks', [4]]
    ]);
    expect(sections[0].items[0]).toMatchObject({
      title: '书三',
      cover: '/files/three.jpg',
      description: '简介'
    });
    expect(sections[1].items[0]).toMatchObject({ cover: '/files/two.jpg', author: '作者' });
  });

  it('rejects a page without recognized recommendations', async () => {
    await expect(fetchHomePage(async () => '<p>unavailable</p>')).rejects.toThrow(
      '未找到首页推荐栏目'
    );
  });
});
