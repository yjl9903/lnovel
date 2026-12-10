import { and, asc, eq, inArray, ne } from 'drizzle-orm';

import {
  type NovelPageResult,
  type NovelVolumePageResult,
  type NovelChapterPagesResult
} from 'bilinovel';

import { database } from '../database';
import { biliChapters, biliNovels, biliVolumes } from '../schema';

export type NovelResult = NovelPageResult & {
  fetchedAt: Date;
  done: boolean;
  isDeleted: boolean;
};

export type NovelVolumeResult = NovelVolumePageResult & {
  fetchedAt: Date;
  done: boolean;
  isDeleted: boolean;
};

export type NovelChapterResult = NovelChapterPagesResult & { vid: number; fetchedAt: Date };

export async function getNovelCovers(nids: number[]) {
  const covers = new Map<number, string>();
  if (nids.length) {
    const rows = await database
      .select({ nid: biliNovels.nid, cover: biliNovels.cover })
      .from(biliNovels)
      .where(inArray(biliNovels.nid, nids));
    for (const { nid, cover } of rows) {
      if (cover) covers.set(nid, cover);
    }
  }
  return covers;
}

/**
 * 从数据库查询 novel 信息
 * @param nid novel id
 * @param done 数据库 novel 信息是否必须抓取完成
 * @returns
 */
export const getNovelFromDatabase = async (
  nid: string,
  done = true
): Promise<NovelResult | undefined> => {
  const [novel] = await database.select().from(biliNovels).where(eq(biliNovels.nid, +nid));

  if (novel && ((done && novel.done) || !done)) {
    const volumes = await database
      .select()
      .from(biliVolumes)
      .where(eq(biliVolumes.nid, +nid))
      .orderBy(biliVolumes.vid);

    return {
      nid: novel.nid,
      name: novel.name,
      authors: novel.authors || [],
      description: novel.description,
      cover: novel.cover || undefined,
      labels: novel.labels || [],
      updatedAt: novel.updatedAt,
      fetchedAt: novel.fetchedAt,
      done: novel.done || false,
      isDeleted: novel.isDeleted || false,
      volumes: volumes.map((vol) => ({
        nid: +nid,
        vid: vol.vid,
        title: vol.name,
        cover: vol.cover || '',
        volume: vol.volume
      }))
    };
  }

  return undefined;
};

/**
 * 获取数据库中的所有 novel, 根据 done 状态筛选
 * @returns
 */
export const getNovelsFromDatabase = async ({ done }: { done?: boolean } = {}): Promise<
  Omit<NovelResult, 'volumes'>[]
> => {
  const novels = await database
    .select()
    .from(biliNovels)
    .where(done === true || done === false ? eq(biliNovels.done, done) : undefined)
    .orderBy(biliNovels.nid);

  return novels.map((novel) => {
    return {
      nid: novel.nid,
      name: novel.name,
      authors: novel.authors,
      description: novel.description,
      cover: novel.cover || undefined,
      labels: novel.labels || [],
      updatedAt: novel.updatedAt,
      fetchedAt: novel.fetchedAt,
      done: novel.done || false,
      isDeleted: novel.isDeleted || false
    };
  });
};

export const getNovelVolumeFromDatabase = async (
  nid: string,
  vid: string,
  done = true
): Promise<NovelVolumeResult | undefined> => {
  const [novel] = await database.select().from(biliNovels).where(eq(biliNovels.nid, +nid));

  if (novel) {
    const [volume] = await database.select().from(biliVolumes).where(eq(biliVolumes.vid, +vid));

    if (volume && ((done && volume.done) || !done)) {
      const chapters = await database
        .select()
        .from(biliChapters)
        .where(eq(biliChapters.vid, +vid))
        .orderBy(asc(biliChapters.index), asc(biliChapters.cid));

      return {
        nid: volume.nid,
        vid: volume.vid,
        name: volume.name,
        authors: novel.authors,
        labels: volume.labels,
        description: volume.description,
        cover: volume.cover || '',
        chapters: chapters.map((ch) => ({ nid: +nid, vid: +vid, cid: ch.cid, title: ch.title })),
        updatedAt: volume.updatedAt,
        fetchedAt: volume.fetchedAt,
        done: volume.done || false,
        isDeleted: volume.isDeleted || false
      };
    }
  }

  return undefined;
};

export const getNovelChapterFromDatabase = async (
  nid: string,
  cid: string
): Promise<NovelChapterResult | undefined> => {
  const [chapter] = await database
    .select()
    .from(biliChapters)
    .where(and(eq(biliChapters.nid, +nid), eq(biliChapters.cid, +cid)));

  if (chapter) {
    return {
      nid: +nid,
      vid: chapter.vid,
      cid: +cid,
      title: chapter.title,
      content: chapter.content,
      images: chapter.images,
      fetchedAt: chapter.fetchedAt
    };
  }

  return undefined;
};

export const updateNovelChapterToDatabase = async (chapter: NovelChapterPagesResult) => {
  const resp = await database
    .update(biliChapters)
    .set({
      content: chapter.content,
      images: chapter.images,
      fetchedAt: new Date()
    })
    .where(and(eq(biliChapters.cid, chapter.cid), ne(biliChapters.content, chapter.content)))
    .returning({ cid: biliChapters.cid });

  return resp.length > 0;
};

export const markNovelAsDeletedInDatabase = async (nid: number | string) => {
  const rows = await database
    .update(biliNovels)
    .set({
      isDeleted: true,
      done: true,
      fetchedAt: new Date()
    })
    .where(eq(biliNovels.nid, +nid))
    .returning({ nid: biliNovels.nid });

  return rows.length > 0;
};
