# 测试与验证

TypeScript 测试分布在各 workspace 的 `test/`，使用 Vitest。Aidoku 源单独使用 [WASM 测试运行器](architecture/aidoku.md#构建验证和安装)。测试应验证可观察行为，使用确定的输入和独立临时资源，不依赖真实抓取、远端浏览器 token 或生产数据库。

## 现有覆盖

| 测试文件                                      | 验证内容                                                                                          | 隔离边界                                                       |
| --------------------------------------------- | ------------------------------------------------------------------------------------------------- | -------------------------------------------------------------- |
| `apps/aidoku/test/source.rs` | 首页卡片到详情、书单分页、旧版服务书单回退、跨实例搜索缓存、过期与离线重试、分卷刷新、详情到目录的请求次数、含坏图的正文，以及多卷原篇名的显示、同名篇区分和跨卷续读顺序 | Aidoku WASM 运行器与本地响应样本 |
| `packages/bilinovel/test/home.test.ts` | 首页栏目、作品顺序、封面关联、去重及空首页错误 | 本地 HTML |
| `packages/bilinovel/test/novel.test.ts`       | 小说、卷、分页章节、图片转换和下架识别                                                            | 从 `__assets__/` 读取 HTML，使用快照                           |
| `apps/server/test/bilinovel.routes.test.ts`   | 首页栏目与封面补齐、JSON 命名空间迁移、原 RSS/图片契约、筛选与 force、错误及超时                                      | 真实路由/中间件与 RSS 序列化，替换数据库/工作流/网络/Folo 边界 |
| `apps/server/test/bilinovel.database.test.ts` | 下架标记后保留已有小说与卷数据                                                                    | 临时 SQLite，运行真实迁移                                      |
| `apps/web/test/gateway.test.ts`               | JSON 与保留资源分流、旧 JSON 路径交给页面、方法/请求体/取消、允许 RSS 抓取的 SEO 文件、SSR 请求头 | 注入 fetch handler                                             |
| `apps/web/test/top.test.ts`                   | Query hydration、SSR 失败重试、实例隔离和响应解析                                                 | mock API 获取边界                                              |
| `apps/web/test/novel.test.ts`                 | 详情 Query 恢复与隔离、ID/响应校验、404 不重试、简介纯文本转换、日期和 SEO                        | mock API 获取边界                                              |
| `apps/web/test/server.test.ts`                | 经网关访问真实 Server 的状态、正文、ETag、缓存语义与新 API 请求日志关联                           | 临时 SQLite，仅调用不触发抓取的路由                            |
| `apps/web/test/env.test.ts`                 | 各启动入口与工具配置的 env 路径、优先级、空值及文件读取错误                                      | 临时目录与子进程；CLI 仅查看帮助                              |
| `apps/web/test/production.test.ts`            | 客户端依赖隔离、生产首页/详情 SSR、站内入口、静态资源、SEO、404、下架/空态与并发请求              | 子进程运行构建产物，loader 用固定 API 替身替换 Server          |
| `apps/web/test/volume-epub.test.ts`           | EPUB ZIP、目录与阅读顺序、内部引用、XHTML 清理、元数据、图片格式及失败取消                        | 本地 JSON/图片 fixture、受控 fetch 和 AVIF 转换替身            |
| `apps/web/test/volume-download.test.tsx`      | 点击后生成、任务排重、Sonner toast 更新/取消/重试/清理、页面切换、迟到结果与 URL 回收             | jsdom、React act，替换生成边界                                 |
| `packages/lnovel/test/index.test.ts`          | 占位断言                                                                                          | 不验证 CLI 业务                                                |

详情生产 fixture 包含成功、缺失、下架、空数据、错误、超时和无效响应；未知卷页/章节页同时断言不请求小说 API。详情 SSR 同时断言不请求卷或章节 API；生产 fixture 提供确定的卷、正文与图片响应，供浏览器下载验收。浏览器验收应检查 375px 手机和桌面布局、长标题、封面失败、首页跳转、前进后退、恢复后的 SEO，以及 SSR 恢复后不立即重复请求。

生产构建测试验证 Web 产物与 API 边界组合，不等价于完整在线抓取测试。当前没有覆盖浏览器回退、真实外站可用性或完整工作流更新链路的端到端测试；不要将已有测试通过表述为这些能力已验收。

## 验证命令

跨包、构建或服务边界变更，在根目录执行：

```sh
pnpm build
pnpm typecheck
pnpm test:ci
```

CI 使用 mise 设置 Node.js 和 pnpm，以 `mise.toml` 和 `pnpm-lock.yaml` 作为 pnpm store 缓存键的输入，执行冻结安装、构建和 `test:ci`。类型检查由 Turbo 的测试依赖触发。根 `mise.toml` 和 `tsconfig.json` 参与 Turbo 任务缓存，workspace 的 TSX、HTML fixture 和快照也包含在默认输入中。完整检查成功后，无新改动或未解决疑点时无需重复运行。

已有最新构建产物时，可按改动范围执行：

```sh
pnpm --filter bilinovel test:ci
pnpm --filter @lnovel/server test:ci
pnpm --filter @lnovel/web test:ci
```

Web 生产测试要求 `apps/web/dist/` 存在且对应当前代码；Web 的真实 Server 测试也通过包入口加载 Server 构建产物。首次安装或修改其依赖后先运行根构建。

## 新增和维护测试

- 解析修改使用可复用 HTML fixture，断言公开结果与有意义的失败场景；快照更新需逐项审阅。
- 数据库测试先设置临时 `DATABASE_FILE`，再动态导入数据库模块；结束后清理临时资源。
- 网关和页面状态测试使用可控请求边界，保留被测模块的真实行为。需要验证真实 API 契约时沿用 `server.test.ts` 的装配方式。
- SSR 和浏览器依赖边界变化需要覆盖生产产物，不能只验证源码函数。
- 新增抓取、缓存或重试测试应替换外部网络与时钟边界，验证结果和副作用，不依赖真实站点或长时间等待。
- 不为了凑覆盖率给空实现添加机械断言，也不为纯文档改动新增业务测试。

纯文档修改检查链接、路径、脚本名称与实现事实；交付说明列出实际检查和未执行的运行验收。手工请求真实业务接口会触发抓取，不能混同于离线检查。

## EPUB 验收

新增导出测试只使用 `apps/web/test/fixtures/epub.ts` 的本地数据。ZIP 验证要检查 mimetype 首项不压缩、manifest 和 XHTML 内部引用、spine 顺序、贡献者文本及所有必需资源；不只断言文件扩展名。

浏览器验收可启动带 `apps/web/test/fixtures/loader.mjs` 的生产入口，使用端口 0 和独立临时工作目录，避免加载真实 SQLite 和抓取。检查 375px 与桌面布局、按钮顺序、懒加载、完整下载、未就绪、失败重试及取消；确认状态只出现在 toast 中，进度更新不堆积通知，离开页面后不残留通知；长卷名换行时 loading 图标仍对齐标题首行，取消或重试按钮在文案下方单独一行。下载文件再由 EPUBCheck 校验，并检查阅读器中的封面、目录、正文和插图；jsdom 与模拟图片转换不能代替真实浏览器解码或阅读器验收。

EPUBCheck 是独立验收工具，不作为 Web 运行依赖；可使用相邻 epubook 仓库已安装的 `scripts/epubcheck.sh` 检查临时生成文件，不把生成文件提交到仓库。

EPUB 命名回归覆盖分卷标题已含小说名、分卷采用不同译名、长书名、中文与 XML 特殊字符、空标题/空卷号回退，并解压核对文件名、`dc:title`、封面替代文本和简介最终回退值的一致性。
