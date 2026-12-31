# Fork 发版（`-fix.N`）与流水线

本仓库按「fork 上游仓库统一口径」发版：**版本号 = 上游版本 + `-fix.N`**（如
`v0.1.0-fix.1`），镜像 tag 与 release tag 一致。上游 `Cargo.toml` 当前版本为
`0.1.0`，故首个自有版本是 `v0.1.0-fix.1`，之后 `N` 每次自有发版递增。

## 流水线（.github/workflows）

三个 workflow 全部带 **fork 门控**（`if: github.repository != 'dkaraush/tinyasr'`，
在上游仓库是 no-op），且只用显式 `v*-fix.*` 形态触发发版，不会被上游将来可能
新增的 `v*.*.*` 规则捡走：

| workflow | 触发 | 做什么 | 镜像 tag |
| --- | --- | --- | --- |
| `ci.yml` | PR + push `dev` | `server/` 的 `fmt --check` / `clippy` / `test`（先构建根 crate 的 `libtinyasr.a`） | — |
| `image.yml` | push `dev` / `workflow_dispatch` | 用 `server/Dockerfile` 构建 linux/amd64 并推 `ghcr.io/dolfly/tinyasr` | `dev`（或手动指定） |
| `release.yml` | push tag `v*-fix.*` | 构建推镜像 + 创建 GitHub Release（notes + digest + pull 命令），拒绝覆盖已有 release | `<tag>` |

约束：**不产出浮动 `latest`**；`image.yml` 的 `dev` tag 是显式 tag，不是 `latest`。
镜像仓为 `ghcr.io/dolfly/tinyasr`（IMG 归口），与 DO-815 一致，勿各出各的。

## 发版四步（顺序固定，四步齐了才算交付）

1. **fix 进 `dev`**：自有修复以 PR 落到 `dev`（标题/分支带 issue 编号，不自合，
   合并由测试通过后触发）。
2. **打 tag**：在 `dev` 上打 `v<上游版本>-fix.<N>`（N 递增）并推送：
   ```bash
   git checkout dev && git pull --ff-only origin dev
   git tag v0.1.0-fix.1
   git push origin v0.1.0-fix.1
   ```
3. **CI 构建并推镜像**：`release.yml` 在 tag 上自动触发，产出 linux/amd64 镜像
   `ghcr.io/dolfly/tinyasr:v0.1.0-fix.1` + GitHub Release（含 digest 与
   `docker pull` 命令）。
4. **更新部署并留回滚点**：用新 tag/digest 更新 CT131 部署（`/data/apps/<svc>`），
   记录旧镜像 digest 作为回滚点。**部署只认镜像产物**，禁止在 CT131 上从源码构建。

## 发版产物核验

```bash
# 拉取镜像（用 digest 精确指定）
docker pull ghcr.io/dolfly/tinyasr@<digest>
# 起服务
docker run --rm -p 8000:8000 ghcr.io/dolfly/tinyasr:v0.1.0-fix.1
# 健康检查
curl -s http://localhost:8000/healthz
```

## 流水线体检（dev 首次建立，2026-12-31 补齐）

| 项 | 结论 | 证据 |
| --- | --- | --- |
| 测试 / lint | 已补齐 | `ci.yml`：`server/` fmt/clippy/test；根 crate build 通过 |
| 镜像构建 | 已补齐 | `image.yml` + `release.yml`，`server/Dockerfile` → linux/amd64 |
| release 产出 | 已补齐 | `release.yml`：GitHub Release（notes + digest + pull 命令） |
| tag 形态 | 已补齐 | 显式 `v*-fix.*`，拒绝覆盖既有 release |
| 架构 | linux/amd64 | 两个构建 workflow 均 `platforms: linux/amd64` |
| 浮动 tag | 不适用 | 无 `latest`；`dev` 是显式 tag |
| fork 门控 | 已补齐 | 三个 workflow 均 `github.repository != 'dkaraush/tinyasr'` |

首个真实 `v0.1.0-fix.1` run 的链接与 digest 见对应发版记录（DO-815 / 发版卡）。
