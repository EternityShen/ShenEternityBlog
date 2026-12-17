# ShenEternityBlog

使用 Rust + [iced](https://iced.rs) 构建的跨平台博客应用。同一套代码可以编译为桌面程序，也可以编译为 WebAssembly 在浏览器中运行。

## 环境准备

1. 安装 Rust（edition 2024，建议 1.88 及以上）。
2. 添加 WebAssembly 编译目标：

   ```bash
   rustup target add wasm32-unknown-unknown
   ```

3. 安装 [Trunk](https://trunkrs.dev)（Web 构建工具）：

   ```bash
   cargo install trunk --locked
   ```

   Arch Linux 也可以直接安装 `trunk` 包。

## 在浏览器中运行

开发模式（带热重载）：

```bash
trunk serve
```

然后打开 <http://127.0.0.1:8080>。修改 `src/` 下的代码后会自动重新编译并刷新页面。

发布构建：

```bash
trunk build --release
```

构建产物位于 `dist/`，可以直接用任意静态服务器托管，例如：

```bash
python3 -m http.server -d dist 8080
```

部署到服务器或对象存储时，把 `dist/` 目录整体上传即可；`index.html`、`*.js`、`*_bg.wasm` 三个文件是必需的。

> 部署在子路径（例如 `https://example.com/blog/`）时，请在 `Trunk.toml` 的 `[build]` 中加入
> `public_url = "/blog/"`，然后重新构建，避免资源路径 404。

## 在桌面端运行

```bash
cargo run
```

## 项目结构

```
.
├── Cargo.toml        # 依赖与各平台配置（wasm / native）
├── Trunk.toml        # Trunk 构建与开发服务器配置
├── index.html        # Web 入口模板（trunk 据此生成 dist/index.html）
├── src/
│   ├── main.rs       # 程序入口，桌面端与 Web 端共用
│   ├── lib.rs
│   └── ui/
│       ├── app.rs    # 应用状态、消息与视图
│       ├── components/
│       ├── pages/
│       └── styles/
└── dist/             # 构建产物（由 trunk 生成，已加入 .gitignore）
```

## Web 端实现说明

- **渲染后端**：通过 iced 的 `webgl` 特性在浏览器中使用 WebGL2（wgpu 的 WebGL 后端）。浏览器需要支持 WebGL2。
- **字体**：浏览器没有桌面系统字体可用，因此 Web 端启用了 iced 的 `fira-sans` 特性内置字体。缺少该特性时画布会是空白的——这是排查“页面空白”问题时的第一检查点。
- **依赖拆分**：`tokio` 只在桌面端启用；`webgl`、`fira-sans` 只在 `wasm32` 目标启用，见 `Cargo.toml`。
- **体积优化**：`[profile.release]` 已开启 `opt-level = "z"`、`lto`、`strip`，wasm 约 6.6 MB。
- **wasm-opt**：`index.html` 中使用 `data-wasm-opt="0"` 关闭了 trunk 的 wasm-opt 后处理。新版 Rust 生成的 Wasm 需要额外的 binaryen 特性开关才能通过校验，而 Cargo 的 release 配置已经完成了主要的体积优化。如果确实需要，可以自行安装 binaryen 并在构建前把 `wasm-opt` 放进 `PATH`，同时为校验加上 `--enable-bulk-memory` 等参数。
- **加载提示**：`index.html` 中有一个 `#loading` 遮罩，在 `TrunkApplicationStarted` 事件触发后自动移除。

## 常见问题

| 现象 | 原因 / 处理 |
| --- | --- |
| 页面空白，控制台无报错 | 检查是否启用了 `fira-sans` 特性；确认浏览器支持 WebGL2 |
| `trunk build` 报 `running wasm-opt` 失败 | 确认 `index.html` 中保留了 `data-wasm-opt="0"` |
| 资源 404 | 检查部署路径与 `Trunk.toml` 的 `public_url` 是否一致 |
| `cargo run` 编译失败提示找不到 `iced` | 确认 `Cargo.toml` 中 `[dependencies]` 与 wasm 目标下都声明了 `iced` |
