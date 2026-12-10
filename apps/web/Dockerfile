# syntax = docker/dockerfile:1

ARG HOST=0.0.0.0
ARG PORT=3000

ARG APP_HOST=lnovel.animes.garden
ARG FOLLOW_USER_ID=41508082357911552

# Base Image
FROM platformatic/node-caged:26.13.1-slim AS base

LABEL fly_launch_runtime="Node.js"

# Node.js app lives here
WORKDIR /lnovel

# Throw-away build stage to reduce size of final image
FROM base AS build

# Keep installation non-interactive and include development dependencies.
ENV CI=true

# Install packages needed to build node modules
RUN apt-get update -qq && \
    apt-get install --no-install-recommends -y build-essential node-gyp pkg-config python-is-python3 git

# Install node modules
COPY --link package.json pnpm-lock.yaml pnpm-workspace.yaml tsconfig.json mise.toml ./
COPY --link patches ./patches
COPY ./apps/server/package.json ./apps/server/
COPY ./apps/web/package.json ./apps/web/
COPY ./packages/lnovel/package.json ./packages/lnovel/
COPY ./packages/bilinovel/package.json ./packages/bilinovel/

# Use the same pnpm pin as local development and CI.
RUN PNPM_VERSION=$(sed -n 's/^pnpm = "\([0-9.]*\)"$/\1/p' mise.toml) && \
    test -n "$PNPM_VERSION" && npm install -g "pnpm@$PNPM_VERSION"

RUN pnpm install --frozen-lockfile

# Copy application code
COPY --link . .

# Build for production, then explicitly remove development dependencies.
RUN NODE_ENV=production pnpm run build && pnpm prune --prod


# Final stage for app image
FROM base

# Runtime environment; CI settings belong only to the build stage.
ENV NODE_ENV=production

# Copy built application
COPY --from=build /lnovel /lnovel

# 设置 env
ARG HOST=0.0.0.0
ARG PORT=3000
ARG APP_HOST=lnovel.animes.garden
ARG FOLLOW_USER_ID=41508082357911552
ENV HOST=${HOST} PORT=${PORT} APP_HOST=${APP_HOST} \
    FOLLOW_USER_ID=${FOLLOW_USER_ID} \
    DATABASE_FILE=/data/sqlite.db \
    CLOAKBROWSER_CACHE_DIR=/cloakbrowser \
    CHROMIUM_USER_DIR=/data/profile

# 安装 Chromium 所需的系统依赖并预下载 CloakBrowser 二进制
RUN apt-get update && \
    npx playwright-core install-deps chromium && \
    npx cloakbrowser install && \
    rm -rf /var/lib/apt/lists/*

# Start the server by default, this can be overwritten at runtime
EXPOSE ${PORT}

CMD [ "node", "apps/web/cli.mjs", "start" ]
