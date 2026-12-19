# 桌面版自动构建说明（macOS / Windows / Linux）

本项目自 v3.0.0 起使用 **Tauri 2（Rust 后端）+ Vue 3 / Vite / Element Plus 前端**，通过 GitHub Actions 自动构建三个平台的桌面产物。

| 平台 | 架构 | 产物 | 系统要求 |
|---|---|---|---|
| macOS | arm64（Apple Silicon） | `.dmg`、`.app` 打包的 `.zip` | macOS 13.0 (Ventura) 或更新；Intel Mac 不在当前构建目标内 |
| Windows | x64 | 便携版 `.exe`（zip 内）+ NSIS 安装包 `.exe` | Windows 10/11 x64（依赖系统 WebView2） |
| Linux | x64 | `.AppImage`、`.deb` | 主流 x64 发行版（WebKitGTK 4.1） |

> 产物仍然是不签名的：macOS 首次打开需要右键 → 打开，或执行 `xattr -cr "/Applications/PS4 Remote PKG Sender V2.app"`；Windows SmartScreen 需要选择“仍要运行”。

## 构建工作流

工作流文件：[`.github/workflows/build-desktop.yml`](.github/workflows/build-desktop.yml)。

| job | runner | 构建命令 | 产物 |
|---|---|---|---|
| `test` | `ubuntu-22.04` | `npm --prefix web run build && npm --prefix web test && cargo test --workspace` | 不产出安装包，失败会阻止后面的构建 |
| `macos` | `macos-15-intel`（交叉编译 arm64） | `cargo tauri build --target aarch64-apple-darwin --bundles app,dmg` | `.dmg`、`.app` 的 `.zip` |
| `windows` | `windows-latest` | `cargo tauri build --bundles nsis` + 把 `target/release` 里的 Tauri exe 压进 zip | NSIS 安装包、便携版 zip |
| `linux` | `ubuntu-22.04` | `cargo tauri build --bundles appimage,deb` | `.AppImage`、`.deb` |

macOS 为什么用 Intel runner：GitHub 托管 macOS arm64 runner 容量紧张（见旧版 workflow 记录），Intel 池的 `macos-15-intel` 仍可稳定分配，配合 `--target aarch64-apple-darwin` 交叉编译出 arm64 产物。

| 触发方式 | 行为 |
|---|---|
| 向 `master` 提交 Pull Request | 只运行 `test` job（Rust fmt / clippy / 测试 + Web 构建与测试），三平台构建 job 跳过 |
| 推送到 `master` | 先跑 `test`，通过后三平台都构建并上传 artifact |
| 推送 `v*` 标签（如 `v3.0.0`） | 三平台构建成功后，`release` job 创建/更新 GitHub Release 并附上全部产物 |
| Actions 页面手动运行 | 三平台都构建并上传 artifact，不发布 Release |

## 本地构建

需要：Rust stable 工具链（`Cargo.lock` 中的 tauri-runtime / wry / tray-icon 要求 ≥ 1.92）、Node.js 22+、Tauri CLI 2。

```bash
# 前端依赖与构建
npm ci --prefix web
npm --prefix web run build

# 运行测试
npm --prefix web test
cargo test --workspace

# 安装 Tauri CLI 并打当前平台的包
cargo install tauri-cli --version "^2" --locked
cargo tauri build
```

Linux 需要先安装系统依赖：`libwebkit2gtk-4.1-dev librsvg2-dev patchelf libgtk-3-dev libayatana-appindicator3-dev`（Ubuntu 22.04+；不要同时安装 `libappindicator3-dev`，它会与 `libayatana-appindicator3-dev` 冲突）。Windows 需要 WebView2 Runtime（Windows 10/11 自带）。

## 产物说明（Windows 便携版）

Tauri 2 的 Windows bundler 只提供 NSIS 与 MSI 安装包，不再有 electron-builder 那种单文件 `portable` 包装。CI 里的“便携版 zip”就是 `target/release` 下 Tauri 生成的原始 exe（资产已内嵌），依赖系统 WebView2 运行；需要安装向导时使用 NSIS 安装包。

## 发布前人工冒烟

CI 没有 PS4/PS5 真机，也无人值守运行 GUI，发布前需要按设计文档里的冒烟清单手工验证：PS4 RPI 安装/暂停/恢复/进度、PS5 etaHEN 单条与批量、GoldHEN、Range 续传、icon 显示、目录选择、拖拽、托盘/菜单/通知、主题/语言、HB Store 与远程下载窗口（含 Cloudflare 人机验证场景）。
