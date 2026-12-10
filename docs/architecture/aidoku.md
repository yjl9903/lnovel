# Aidoku 小说源

把构建出的 `apps/aidoku/package.aix` 传到手机，在 Aidoku 里导入文件，然后在「浏览」里打开 **lnovel**。最低版本为 Aidoku 0.8.3。源名沿用 [lnovel 包名](../../packages/lnovel/package.json)，图标来自 [Web favicon](../../apps/web/public/favicon.png)。

## 从搜书到阅读

[`lib.rs`](../../apps/aidoku/src/lib.rs) 注册小说源，按 Aidoku 的回调请求书目、详情、目录或正文。[`api.rs`](../../apps/aidoku/src/api.rs) 定义响应类型，调用 `https://lnovel.animes.garden/api/bili` 并解析响应。[`catalog.rs`](../../apps/aidoku/src/catalog.rs) 把书目映射成 Aidoku 作品，处理搜索分页、跨卷章节顺序和目录一致性校验。原站抓取和数据库由 [Server](server.md) 管理。

| 用户操作 | 源的请求与映射 |
| --- | --- |
| 浏览首页 | 读取 `/home`，依次展示轮播、榜单、封面书架和最近更新。推荐卡片以 `nid` 打开详情。旧版服务返回 404 时，首页读取周推荐第一页。 |
| 切换书单 | 最近更新、热门、周推荐、最新入库分别使用 `/wenku` 的 `lastupdate`、`weekvisit`、`weekvote`、`postdate` 排序，按接口返回的总页数翻页。 |
| 搜索 | 首次搜索读取 `/novels` 的全部已入库书目，本地缓存书名、作者、封面和 ID，按书名和作者名筛选，按服务端顺序每页返回 40 本。空关键词可浏览全部已入库作品。 |
| 打开作品 | `/novel/:nid` 提供封面、作者、插画作者、简介与标签。以 `nid` 作为书架条目的稳定标识。 |
| 展开或刷新目录 | Aidoku 请求目录时，在同一源实例里，单独获取详情后的 30 秒内，下一次同书目录请求可复用非空卷清单一次。其他情况重新读取当前卷清单，再按卷读取 `/novel/:nid/vol/:vid`。同一源实例中，最近一本书已抓取完成的非末卷目录可复用一小时，末卷和未完成的卷每次刷新都重新请求。章节以 `cid` 为键，按最新章节在前返回。显示标题由卷标和原篇名组成，例如「第 1 卷 · 第一章」「第 2 卷 · 插图」。优先使用接口的 `volume`，缺失时从卷标题移除前置书名后读取卷标。源将 `chapter_number` 和 `volume_number` 留空，Aidoku 0.9.1 会直接显示标题，并按标题区分篇目。完整显示名重复时，后出现的同名篇追加「（同名篇 2）」等标记。书库仍在抓取时只显示接口已有的章节。 |
| 阅读一章 | `/novel/:nid/chapter/:cid` 提供整章 HTML。源返回一个 Markdown 文本页，分页由阅读器负责。空正文和不匹配的章节 ID 会向阅读器报错。 |

### 连续滚动的单位

一本作品（`nid`）包含分卷（`vid`）。每篇可读正文有独立的 `cid`，映射到一个 Aidoku `Chapter.key`。阅读器在当前篇内排版；从篇尾继续下滚时，用相邻篇的 `key` 请求正文。显示全部篇目时，卷末接到下一非空卷的首篇。若线上分卷接口只返回部分篇目，阅读器也只能续读到接口目录的末尾。

Aidoku 0.9.1 中，在作品详情页的章节菜单选择「排序方式 → 来源顺序」并保留向下箭头（降序），从详情页或书架直接进入阅读器，都能按原书顺序续读。升序时两个入口处理目录的方式不同。详情页会先反转显示列表再传给阅读器，来源顺序升序可正常续读，「章节」或「上传日期」升序则会反转等值条目。启用「从书架直接打开阅读器」时，客户端把排序后的列表直接传给阅读器，采用来源顺序升序会反向续读。

[`cache.rs`](../../apps/aidoku/src/cache.rs) 通过 Aidoku 本地存储保留一份精简书目快照。换关键词、翻页和重新打开源共用该快照；满一小时后，下次搜索刷新。刷新失败时继续提供上次成功的书目，同一实例一分钟后可重试；首次获取失败则返回错误。

[`home.rs`](../../apps/aidoku/src/home.rs) 实现 Aidoku 的 Home 和 ListingProvider，书单标签声明在 [source.json](../../apps/aidoku/res/source.json)。

[`markdown.rs`](../../apps/aidoku/src/markdown.rs) 按原顺序处理文字与插图，保留段落、换行和强调，将 ruby 注音放在正文后的括号内。插图依次尝试 `data-src`、`data-original` 和 `src`。无法解析地址的图片会跳过；仍有文字或有效插图即可阅读，整章没有可读内容时返回错误。封面和正文插图共用 [`urls.rs`](../../apps/aidoku/src/urls.rs) 的图片地址转换规则，已知代理路径归一到当前服务。

## 通过 GitHub Release 分发

首个含 Aidoku 附件的正式版发布后，在 Aidoku「设置 → 源列表」添加下面的地址，然后在「浏览」中安装 lnovel。

```text
https://github.com/yjl9903/lnovel/releases/latest/download/aidoku.json
```

推送项目的 `v*` 标签会触发 [Release 工作流](../../.github/workflows/release.yml)。工作流从标签对应的源码构建并校验 WASM 包，用 Aidoku CLI 生成源列表，再将 `downloadURL` 和 `iconURL` 指向该标签的 Release 附件。工作流直接创建公开的 GitHub Release，随后上传安装包、图标和源列表。站点也可以直接托管该版 `aidoku.json`，安装包和图标均由 GitHub 提供。

当前本机测试固定使用源版本 `1`，可反复打包并手动导入同版本的 `.aix`。Aidoku 0.9.1 按源 ID 替换已安装的包。通过源列表发布更新时，保持源 ID `zh.lnovel`，并将 [source.json](../../apps/aidoku/res/source.json) 的 `info.version` 设为高于上一公开版本的整数。项目的 Git 标签用于定位附件。发布后可下载固定地址的 JSON，核对版本并打开其中两个 URL，分别取得本次发布的安装包和图标。

## 构建、验证和安装

用 VS Code 打开仓库根目录时，rust-analyzer 通过[工作区设置](../../.vscode/settings.json)加载 `apps/aidoku/Cargo.toml`。

使用 Rust、`wasm32-unknown-unknown` 目标和 Aidoku 工具。以下命令从仓库根目录开始。SDK 版本固定在 [Cargo.toml](../../apps/aidoku/Cargo.toml)，打包工具与测试运行器使用相同修订。

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked --git https://github.com/Aidoku/aidoku-rs --rev ae6485e3c14ecd1fd5497d170eae884c68d04a87 aidoku-cli aidoku-test-runner
cd apps/aidoku
cargo test --locked
aidoku package
aidoku verify package.aix
```

Rust 工程独立于根目录的 pnpm 构建。[`test/source.rs`](../../apps/aidoku/test/source.rs) 通过官方 WASM 运行器和本地 JSON、HTML 样本覆盖首页卡片到详情、周推荐回退、书单分页、搜索到正文、跨卷顺序、分页、异常响应及插图位置。包校验检查 WASM 导出、资源和最低版本声明。真机验收可用一部多卷书检查跨卷续读、调整字号后的分页和插图显示。
