# PS4 Remote PKG Sender 重构到 Rust：设计与重构计划

把 PS4 Remote PKG Sender 从 Electron 45 + Vue 2 + Express 整体重写为 Tauri 2 + Rust 后端 + Vue 3 / Vite / Pinia / Element Plus 的 3.0.0 桌面应用，保留全部现有功能（扫描与 PKG/SFO 解析、内置 HTTP 文件服务、PS4 RPI / PS5 etaHEN / GoldHEN 客户端、队列与处理中心、HB Store、遥测、更新检查）与 macOS arm64 / Windows x64 / Linux x64 三平台产物。

- Design: `.artideck/artifacts/document/rust-refactor-plan/doc.xml`
- Read: `node /Users/nulldream/.dsh/skills/artifacts/app/ryugi.cjs get --artifact document/rust-refactor-plan --detail --project-dir /Users/nulldream/orca/workspaces/ps4-remote-pkg-sender/重构到-rust` (through the ryugi:artifacts launcher)
- Boards: none
- Approved: 2026-12-16
