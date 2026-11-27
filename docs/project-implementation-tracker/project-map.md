# 项目地图

## 项目概览

- 用途：为 egui 桌面应用提供可复用的组合组件。
- 主要入口：`README.md`、`src/lib.rs` 和 `AGENTS.md`。

## 索引范围

- 根目录：`.`
- 覆盖：组件接口、交互测试、展示程序、持续集成、项目级技能和 axtext 接入位置。
- 排除：Cargo 缓存、构建产物和桌面截图。

## 目录地图

| Path | Purpose | Open When | Notes |
| --- | --- | --- | --- |
| `src/` | 组件库 | 修改接口或交互 | 默认只依赖 egui |
| `src/integrations/` | 可选第三方组件 | 接入表格、图表、JSON 查看器、文件树或通知 | 每项通过独立 Cargo feature 启用 |
| `tests/` | 无窗口交互测试 | 检查输入与事件 | 模拟 egui 帧 |
| `examples/gallery/` | 桌面展示程序 | 手动验证和查询调用示例 | 工作区中的 eframe 应用 |
| `.agents/skills/` | Codex 项目技能 | 新增组件、排查交互或验证接入 | 在仓库内发现 |

## 关键文件

| Path | Role | Key Symbols / Sections | Read For |
| --- | --- | --- | --- |
| `src/lib.rs` | 公开入口 | 组件和事件类型 | API 范围 |
| `docs/architecture.md` | 架构设计 | 模块和接口 | 宿主与组件职责 |
| `docs/benchmark-grounded-method-research/egui-components/report.md` | 第三方组件目录 | 可选 feature 和上游候选 | 接入示例、许可和版本 |
| `AGENTS.md` | 仓库协作入口 | 技能路由和验证命令 | 开发约定 |
| `.github/workflows/ci.yml` | GitHub CI | stable、MSRV | 格式、静态检查、测试和桌面展示构建 |

## 常用定位

- 相邻的 `../axtext` 是独立 Cargo 包。组件调用在 `src/view.rs`，文件操作和命令派发在 `src/commands.rs`。

## 忽略与未索引

- `target/` 和测试时生成的图像。

## 刷新规则

- 刷新触发：增加组件、变更公开入口或接入路径。
- 最近依据：组件目录和展示加入文件树及通知。

## 最后更新时间

- 2026-11-27 16:09 +0800
