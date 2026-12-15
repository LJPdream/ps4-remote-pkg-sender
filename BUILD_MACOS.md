# macOS（Apple Silicon）自动构建说明

本项目通过 GitHub Actions 自动构建 macOS 安装包：Electron 45 + electron-builder，产物为 **arm64** 架构的 `.dmg` 和 `.zip`，要求 **macOS 13.0 (Ventura) 或更新**。Intel Mac 不在当前构建目标内。

## 构建工作流

工作流文件：[`.github/workflows/build-macos.yml`](.github/workflows/build-macos.yml)，在 `macos-15-intel`（Intel）runner 上运行，并通过 `electron-builder --arm64` 交叉构建 **arm64** 产物（`package.json` 的 `build.mac` 也固定了 arm64）。

为什么不用 Apple Silicon runner：GitHub 已于 2026-11-02 退役 `macos-14`（队列直接拒绝）；自 2026-11 起 GitHub 托管的 macOS arm64 池（`macos-latest`、`macos-15`、`macos-26`）容量紧张，job 排队约 15 分钟仍拿不到 runner 就被取消，报 `The job was not acquired by Runner of type hosted`（本项目 run #3 在 `macos-15`、run #4/#5 在 `macos-latest` 均如此）。Intel 池的 `macos-15-intel` 仍能正常分配 runner（受支持到 2027-11-29），构建出来的包架构由 `--arm64` 决定，仍是 Apple Silicon 版本。

| 触发方式 | 行为 |
|---|---|
| 推送到 `master` | 构建并在 Actions 运行页上传构建产物（artifact） |
| 推送 `v*` 标签（如 `v2.10.5`） | 构建、上传 artifact，并创建/更新对应的 GitHub Release，把 dmg/zip 等作为发布附件 |
| Actions 页面手动运行（Run workflow） | 构建并上传 artifact，不发布 Release |

> 只有 `v*` 标签才会发 Release；日常 push 不会污染 Releases 页面。

### 下载产物

- **发布版**：仓库 [Releases](https://github.com/LJPdream/ps4-remote-pkg-sender/releases) 页面下载 `.dmg`。
- **临时构建**：进入 Actions → 选择对应运行 → 页面底部 Artifacts 下载（需登录 GitHub）。artifact 默认保留 30 天。

### 发版步骤

1. 确认 `package.json` 里的 `version` 已更新（例如 `2.10.4`）。
2. 打标签并推送：
   ```bash
   git tag v2.10.5
   git push origin v2.10.5
   ```
3. 等待 Actions 工作流出绿；Release 页面会出现自动生成的 release notes 与 dmg/zip 附件。
4. 若 Release 内容需要修改，可直接在 GitHub 上编辑。重新推送同一标签不会自动覆盖附件，需要删除旧标签/Release 后重发，或手动重跑工作流并重新上传。

## 安装未签名的 dmg

CI 环境没有 Apple Developer ID 证书，构建时设置 `CSC_IDENTITY_AUTO_DISCOVERY=false`，因此 dmg 是**未签名**的，macOS Gatekeeper 首次打开会提示「无法打开，因为来自身份不明的开发者」。处理方式（任选其一）：

1. **右键打开**：在 Finder 中右键 `.app` → 打开 → 弹窗里再点「打开」。只需这样做一次。
2. **终端移除隔离属性**：
   ```bash
   xattr -cr "/Applications/PS4 Remote PKG Sender V2.app"
   ```
   如果还没复制到 Applications，把路径换成 dmg 挂载卷里的 `.app` 路径。
3. **系统设置**：系统设置 → 隐私与安全性 → 安全性 → 「仍要打开」。

> 不要为了打开应用执行 `sudo spctl --master-disable` 关闭整个 Gatekeeper。

## 本地构建（可选）

需要 Node.js（CI 使用 22 LTS）、macOS 13+ 与 Xcode 命令行工具：

```bash
npm ci
npm run build:mac -- --publish never
```

产物在 `release/`：`PS4 Remote PKG Sender V2-<version>-arm64.dmg`、`.zip`、`.blockmap` 和用于自动更新的 `latest-mac.yml`。

构建脚本已经为 webpack 4 在较新 Node 上加了 `NODE_OPTIONS=--openssl-legacy-provider`，不需要额外设置。

## 常见问题

- **Actions 里 `npm ci` 失败**：确认 `package-lock.json` 与 `package.json` 同步；本地先跑一次 `npm ci`。
- **Actions 里 job 排队约 15 分钟后被取消，提示 `The job was not acquired by Runner of type hosted`**：GitHub 托管的 macOS arm64 runner 容量不足，与代码无关。工作流已改用 Intel 池的 `macos-15-intel`；如果 Intel 池也排队，稍后重跑或换时间重跑，不要改回 `macos-latest` / `macos-15` / `macos-26` 等 arm64 标签（容量同样紧张，且 `macos-latest` 会漂移）。
- **构建最后报 `GitHub Personal Access Token is not set` / GH_TOKEN**：`package.json` 保留了上游的 `build.publish` 配置，CI 或本机有 CI 环境变量时 electron-builder 会隐式触发发布。构建命令必须带 `-- --publish never`，发布交给 `softprops/action-gh-release`。
- **打 tag 后没有 Release**：标签必须以 `v` 开头；检查仓库 Settings → Actions → Workflow permissions 是否允许读写（`contents: write`）。
- **下载的 dmg 提示已损坏 / 打不开**：先按上面「安装未签名的 dmg」处理；仍失败则对比 Actions 运行页的 artifact 是否完整，必要时重新下载。
- **想改构建目标/最低系统版本**：改 `package.json` 的 `build.mac`（当前 arm64 + macOS 13.0），不需要改工作流。
