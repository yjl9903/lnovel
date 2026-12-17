# 开发与配置

本文命令除另有说明外，均在仓库根目录执行。

## 环境与安装

本地、GitHub CI 和 Release 都使用 `mise.toml` 固定的 Node.js 26.15.0 和 pnpm 12.23.0。根 `package.json` 的 `engines.node` 声明 Node.js >=24，`devEngines.packageManager` 声明兼容的 pnpm 范围。升级时同步检查这两个文件。Docker 的 Node.js 由 `apps/web/Dockerfile` 中固定的 `platformatic/node-caged` 镜像提供，pnpm 版本取自同一份 `mise.toml`。

已安装并激活 mise 的开发环境，在根目录执行：

```sh
mise install
pnpm install --frozen-lockfile
```

未激活 mise 的 shell 可通过 `mise exec -- pnpm <命令>` 使用项目版本。依赖安装使用仓库的 `pnpm-workspace.yaml`，其中声明了允许构建的包、hoist 配置、flomise 补丁和 EPUB beta 包的版本年龄例外。

从 CloakBrowser 0.5.x 升级或首次使用本地抓取时，先在当前 shell 设置 `CLOAKBROWSER_LICENSE_KEY`，或在交互终端运行 `pnpm --filter @lnovel/server exec cloakbrowser login` 保存许可证，然后准备浏览器二进制：

```sh
pnpm --filter @lnovel/server browser:prepare
```

`browser:prepare` 直接调用 CloakBrowser CLI，需通过当前进程环境或同一缓存目录中的已保存许可证获取密钥。Web 和 Server 运行时也可从各自加载的 `.env` 读取 `CLOAKBROWSER_LICENSE_KEY`。离线测试无需准备二进制。Linux 运行所需系统依赖可对照 `apps/web/Dockerfile`。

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

环境变量通过 Node.js 原生 `process.loadEnvFile()` 加载：

- Web 开发配置和生产启动器依次读取 `apps/web/.env`、根 `.env`，路径相对入口文件定位，不受启动工作目录影响。
- 独立 Server CLI 和 Drizzle 配置读取启动工作目录下的 `.env`。

已有进程环境变量（包括空字符串）优先，多个文件中先加载的值优先。缺失文件（`ENOENT`）跳过，其他读取错误抛出。加载在日志初始化和业务模块导入前完成；数据库导入即连接并迁移。

`.env` 使用 `KEY=value` 语法，不展开 `${VAR}`，不支持 `DOTENV_CONFIG_*` 配置。文件中的 `NODE_OPTIONS` 不会重新配置当前 Node.js 进程。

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
| `CLOAKBROWSER_CACHE_DIR` | 交由 CloakBrowser 管理；镜像设为 `/data/cloakbrowser` | 浏览器二进制缓存 |
| `CLOAKBROWSER_LICENSE_KEY` | 使用 CloakBrowser 已保存的许可证；无有效许可证时本地浏览器无法启动 | 本地浏览器下载和启动 |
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
