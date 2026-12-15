# 性能基准与 Rust 重构评估结论

环境：Apple M1 Pro (arm64)、macOS、Node v22.22.3（与 CI 相同的 Node 22 主版本）。

复现：

```bash
npm test                       # 26 个 node:test 单测（纯 Node，无 Electron 依赖）
npm run bench -- --label review   # 一次运行同时测 baseline 与 optimized
```

`npm run bench` 等价于 `node --expose-gc bench/run.js`，每次运行都会同时测 baseline 和 optimized 两种实现，结果写入 `bench/results/<label>.json`（已 gitignore，`--label` 只决定文件名）。夹具由 `bench/fixtures.js` 生成：格式合法的合成 PKG（0x20 header + 32 字节表项 + param.sfo + icon0.png），包含 `scan-10/100/1000` 目录、`single.pkg` 和 256 MB 稀疏文件 `large-256m.pkg`。

- **baseline** = 改造前的机制：`readdirSync` 递归 + 无上限 `Promise.all` 调 `@njzy/ps4-pkg-info`（每个文件 4 条 `createReadStream`：header、table、param.sfo、icon0）；每个 PKG 注册 2 条 express 路由；`icon0.png` 每次重新解析；`file.logs` 无上限 `unshift`。
- **optimized** = 本次 Phase 1：async readdir + 8 并发 + 单 fd 精确读取 + SFO 缓存；单条 catch-all 路由 + Map 查表；图标 LRU 缓存；日志限长 + 冻结大对象。

## 1. 扫描 + SFO 解析（`readSFOHeader` 开启）

| 文件数 | 模式 | 耗时 ms | 事件循环延迟 p99 ms |
|---:|---|---:|---:|
| 10 | baseline | 9.2 | 0 |
| 10 | optimized | 4.4 | 0 |
| 100 | baseline | 26.2 | 18 |
| 100 | optimized | 8.1 | 0 |
| 1000 | baseline | 178.2 | 39.1 |
| 1000 | optimized | 65.0 | 10.0 |

这里不比较堆增长：baseline/optimized 在同一进程里顺序测量，optimized 开始前的 GC 会回收 baseline 留下的垃圾，`heapDeltaKB` 会出现负值，不能说明内存保留量（因此扫描结果不再输出该列）。optimized 的 SFO 缓存是模块级 Map，按 path + 目标文件 mtime + size 缓存（symlink 跟随目标），上限 5000 条，属于线性但有界的保留。

## 2. 路由查找（express，最坏情况命中最后一个文件，1500 次 keep-alive 请求）

| 文件数 | 模式 | 路由数 | req/s | p50 ms | p99 ms |
|---:|---|---:|---:|---:|---:|
| 100 | baseline | 200 | 5196 | 0.17 | 0.43 |
| 100 | optimized | 1 | 6217 | 0.14 | 0.34 |
| 1000 | baseline | 2000 | 2288 | 0.40 | 1.00 |
| 1000 | optimized | 1 | 7095 | 0.12 | 0.48 |

这里只测稳态请求的查找吞吐，未单独测“文件列表变更时重建路由”的开销（旧实现重建 Router 并注册 2N 条路由，新实现只重建 Map）。

## 3. 文件下载数据面（`res.download`，256 MB 稀疏 PKG，localhost 回环）

| 场景 | 吞吐 MB/s | TTFB ms | CPU%（客户端+服务端同进程） |
|---|---:|---:|---:|
| 单流 | 779.9 | 1.12 | 167.6 |
| 4 并发流（各 32 MB） | 1099.3 | 3.05 | 167.2 |

Range 续传：`Range: bytes=1048576-1114111` → `206`、65536 bytes、`Content-Range: bytes 1048576-1114111/268435456`，通过。

Phase 1 没有改数据面，所以这一项在改造前后是同一实现：回环单流约 780 MB/s，是 1GbE（≈125 MB/s）的 6 倍以上，PS4 场景（通常单流）的瓶颈不在 Node 的 JS 发送逻辑。

## 4. `icon0.png` 解析（ms/op）

| 模式 | 首次 | 后续平均 |
|---|---:|---:|
| baseline（每次重新解析） | 0.88 | 0.35 |
| optimized（新解析器 + LRU 缓存） | 0.34 | 0.02 |

## 5. 进度轮询日志（1638 次 = 1 小时 @ 默认 2.2 s，单文件）

| 模式 | 保留条数 | 堆增长 KB |
|---|---:|---:|
| baseline | 1638 | 304 |
| optimized | 200 | 26 |

（只测了纯数组；真实应用里每条还会被 Vue 响应式观察，并通过 IPC 复制到 PS4 日志窗口，开销更大。）

## 结论

- 实测瓶颈都在 JS/架构层：扫描的同步递归与无上限并发、按文件数增长的路由表、无上限日志、重复解析图标。Phase 1 已把它们压下去：扫描 2.7×、事件循环 p99 39 → 10 ms、1000 文件路由吞吐 3.1×、图标重复请求约 17×、日志内存约 12×。
- **Phase 2 的 Rust 决策门没有被触发**：数据面是 I/O bound，回环吞吐远高于目标网络；没有大文件哈希/校验功能；Node 进程在目标吞吐下没有打满单核的证据。因此本次不引入 Rust。
- 若以后新增 >1GbE 多流服务、大文件哈希/签名校验，或真实测量显示 Node 数据面成为瓶颈，按计划只把 `/files` 数据面替换成 Rust sidecar（同 URL 契约、保留 Range/ETag、可回退），不重写 Electron/Vue 外壳。

## 注意事项

- 合成夹具不是真实 PKG；真实 icon 更大，缓存收益会更明显，但首次解析仍是毫秒级。
- HTTP bench 的客户端与服务端在同一进程，CPU% 是两者之和，不能直接当作“服务端单核占用”；只用于相对比较。
- CI 没有 PS4 实机：发布前仍需人工冒烟 PS4 RPI 安装、PS5 etaHEN、GoldHEN 路径与 Range 续传。
