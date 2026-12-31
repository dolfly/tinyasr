# 上游同步（dkaraush/tinyasr → dolfly/tinyasr）

本仓库是 [dkaraush/tinyasr](https://github.com/dkaraush/tinyasr) 的 fork，按「fork
上游仓库统一口径」维护两条线：

| 分支 | 角色 | 规则 |
| --- | --- | --- |
| `main` | 上游镜像 | **永不**提交 fork 自有改动，只接收上游同步 |
| `dev`  | fix + release 线 | 自有修复与发版都落这里，不直推 `main` |

## 同步做法

`main` 与上游 `dkaraush:main` 保持 identical（ahead 0 / behind 0）。同步是一次
fast-forward，把上游 `main` 直接推给 fork 的 `main`，不经过本地 checkout：

```bash
# 首次：注册上游 remote（已注册可跳过）
git remote add upstream https://github.com/dkaraush/tinyasr.git

# 拉取上游
git fetch upstream main

# 把上游 main 直接推给 fork main（纯镜像，fast-forward）
git push origin upstream/main:main

# 记录本次对齐的上游 sha（见下方「对齐记录」）
```

约束：

- **不 `--force`**：`main` 没有 fork 自有提交，永远是 fast-forward；一旦需要
  `--force` 就说明 `main` 被污染了，先停下来查（`git rev-list --first-parent
  origin/main` 应全是上游 commit）。
- **不 merge / rebase**：同步只用 fast-forward，不在 `main` 上做合并或变基。
- **不提交**：`main` 上的任何 fork 提交都属违规。

## 校验

同步后确认一致（应输出 identical / 0 ahead 0 behind）：

```bash
git fetch upstream main
git rev-parse origin/main upstream/main      # 两个 sha 应相同
```

## 对齐记录

每次同步后，把「对齐到的上游 commit sha」记进下表（`main` 即该 sha 的镜像）：

| 日期 | 上游 commit sha（`dkaraush:main`） | fork `main` 同步后 sha | 备注 |
| --- | --- | --- | --- |
| 2026-12-31 | `c2e03f26442ab2e4b9e14c3919a85eede2f86d84` | 同左（identical） | 初始镜像，fork 建立时已一致 |
