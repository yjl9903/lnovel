# 开发与配置

本文命令除另有说明外，均在仓库根目录执行。

## 环境与安装

根 `package.json` 要求 Node.js `>=24`，固定包管理器为 `pnpm@12.3.4`。当前 Node.js 版本配置并未统一：`.node-version` 为 `v26.1.0`，CI 使用 `26.8.1`，Renovate 工作流使用 `24.20.0`，Docker 基础镜像为 `platformatic/node-caged:26.3.1-slim`。复现问题时应注明实际运行版本。

按照 [pnpm 官方安装指南](https://pnpm.io/installation)，已有 pnpm `>=11.10.0` 时可在项目根目录执行 `pnpm self-update 12.3.4` 更新项目版本约束；没有 pnpm 时使用 `npx get-pnpm 12.3.4` 安装。pnpm 12 是原生可执行文件，通过 npm 安装需要 Node.js `>=22.13`，本项目仍要求 Node.js `>=24`。不要使用未指定版本的 `latest`，该标签目前仍指向 pnpm 11。

本地、CI 的 `pnpm/action-setup` 和 Docker 的 npm 安装步骤都以根 `package.json#packageManager` 为版本来源。依赖安装继续使用冻结锁文件：

```sh
pnpm install --frozen-lockfile
```

从 pnpm 11 升级时，按[官方 v12 差异说明](https://pnpm.io/blog/whats-different-in-pnpm-12)保留现有 `pnpm-workspace.yaml` 配置与 v9 锁文件格式，包括 `allowBuilds`、hoist、shell emulator 和 flomise 补丁。仓库未使用已移除的 `--resolution-only`，也没有需要重新解析的 Git 依赖。包管理器自动切换可能在锁文件前部记录自身依赖；这与应用依赖是不同的 YAML 文档。

首次需要本地抓取时准备浏览器二进制：

```sh
pnpm --filter @lnovel/server browser:prepare
```

此命令下载 CloakBrowser，不是普通离线测试的前置条件。Linux 运行所需系统依赖可对照 `apps/web/Dockerfile`。

## 本地启动

```sh
pnpm web:dev
```

`pnpm dev` 等价于上述入口。脚本先构建 Web 的 workspace 依赖，再启动 Vite，开发服务默认监听 `0.0.0.0:3000`。JSON `/api/bili/*`、原 `/bili/.../feed.xml` RSS 和图片代理由同一进程内 Server 提供，其他 `/bili` 路径交给 Web 页面；可直接打开 `/bili/novel/:nid` 查看小说详情与分卷。首页和详情预取都可能触发真实抓取，离线验收应使用测试 fixture。修改 Server 或业务包后停止并重新运行该命令，使依赖产物更新。

只调试 API 时先构建依赖，再启动源码入口：

```sh
pnpm build
pnpm server:dev --host 127.0.0.1 --port 3001
```

构建后运行生产入口：

```sh
pnpm build
pnpm web:start --host 127.0.0.1 --port 3000
# 独立 API 入口
pnpm server:start --host 127.0.0.1 --port 3001
```

Web 和独立 Server 的生产入口都可省略 `start`，用 `start --help` 查看启动参数。`--host`、`--port` 优先于 `HOST`、`PORT`，默认监听 `0.0.0.0:3000`。端口须为 0 至 65535 的整数，传入 0 时由系统分配可用端口。追加 `--cron` 可启用定时更新。

## 环境变量

Web 开发配置和生产启动器依次读取 `apps/web/.env`、根 `.env`，已有进程环境变量优先。独立 Server 使用 `dotenv/config`，默认从启动工作目录读取 `.env`。数据库导入即连接并迁移，因此配置必须在导入之前生效。

本地 `.env` 最小示例（路径替换为自己的绝对路径，父目录需已存在）：

```dotenv
HOST=127.0.0.1
PORT=3000
DATABASE_FILE=/absolute/path/to/lnovel-dev.db
CHROMIUM_USER_DIR=/absolute/path/to/lnovel-profile
```

| 变量 | 默认或未设置时行为 | 用途 |
| --- | --- | --- |
| `HOST`、`PORT` | 生产启动为 `0.0.0.0:3000` | HTTP 监听；Web dev 的默认地址由脚本固定 |
| `DATABASE_FILE` | 工作目录下 `lnovel.db` | SQLite 数据文件 |
| `CHROMIUM_USER_DIR` | 工作目录下 `.profile` | 本地浏览器 profile |
| `CLOAKBROWSER_HEADLESS` | 无头；设为字符串 `false` 时有头 | 本地浏览器调试 |
| `CLOAKBROWSER_CACHE_DIR` | 交由 CloakBrowser 管理；镜像设为 `/cloakbrowser` | 浏览器二进制缓存 |
| `SCRAPELESS_TOKEN` | 无 token 时远端连接失败 | 本地失败后的远端浏览器回退 |
| `APP_HOST` | `lnovel.animes.garden` | cron 内部请求的主机名，不含协议；不控制 Web SEO |
| `FOLLOW_USER_ID` | 跳过 Folo feed ID 查询与保存 | Folo 映射和 RSS challenge |

`WEB_ASSET_ROOT` 由 Web 启动器设置为构建产物路径，不需手动配置。Server CLI 中的 `--secret`、`--redis-uri` 只有参数声明，当前没有对应鉴权或 Redis 实现，不应作为已生效配置使用。

## 常用检查

```sh
pnpm build
pnpm typecheck
pnpm test:ci
```

根 `turbo.json` 中，构建依赖上游构建，类型检查依赖上游构建，`test:ci` 依赖本 workspace 的构建和类型检查。包级测试命令不会自动补齐根流水线的所有前置步骤，详见 [测试说明](testing.md)。

`pnpm format` 只格式化 JS/TS 源码，不包含 Markdown。修改文档后核对相对链接、命令与代码事实。

数据库 schema 与迁移位于 `apps/server/src/schema/`、`apps/server/drizzle/`。schema 修改后可用 `pnpm --filter @lnovel/server drizzle:generate` 生成候选迁移，再审阅 SQL 和临时数据库验证；服务启动会应用迁移，运行前先确认数据路径。
