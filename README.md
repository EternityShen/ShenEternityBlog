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
├── build.rs          # 扫描 post/，生成文章 slug 清单
├── Trunk.toml        # Trunk 构建与开发服务器配置
├── index.html        # Web 入口模板（trunk 据此生成 dist/index.html）
├── post/             # 文章内容（.gitignore 忽略，只保留 .keep）
│   └── <slug>/
│       ├── mete.toml     # 标题 / 日期 / 摘要 / 封面
│       ├── article.md    # 正文 Markdown
│       └── images/       # 可选，封面和正文图片
├── src/
│   ├── main.rs       # 程序入口，桌面端与 Web 端共用
│   ├── lib.rs
│   ├── content.rs    # 文章加载（桌面读文件 / Web fetch + TOML 解析）
│   └── ui/
│       ├── app.rs    # 应用状态、消息与视图（顶层响应式入口）
│       ├── fonts.rs  # 跨平台字体配置与 Web 端内置字体
│       ├── responsive.rs  # 断点、SizeClass 与 Viewport
│       ├── utils.rs  # 跨平台打开链接
│       ├── components/
│       │   ├── hero.rs            # 首屏横幅（图片 + 引言）
│       │   ├── article_list.rs    # 文章列表（宽屏 2 列 / 窄屏 1 列，纵向滚动）
│       │   ├── article_detail.rs  # 文章详情（Markdown + 返回按钮）
│       │   ├── sponsor.rs         # 赞助页（微信 / 支付宝二维码）
│       │   ├── widgets/
│       │   │   └── article_item.rs  # 单张文章卡片
│       │   └── ...
│       ├── pages/
│       └── styles/
├── assets/
│   ├── fonts/        # Web 端内置的中文字体子集
│   ├── favicon.png   # 网页图标（128×128，圆形）
│   ├── apple-touch-icon.png # iOS 主屏图标（180×180）
│   ├── sponsor_icon.svg # 赞助按钮图标
│   ├── zz_wechat.png # 微信赞助码
│   └── zz_zfb.jpg    # 支付宝赞助码
├── scripts/
│   ├── gen-cjk-subset.sh  # 重新生成上面的中文字体子集
│   └── gen-favicon.sh     # 用头像重新生成网页图标
└── dist/             # 构建产物（由 trunk 生成，已加入 .gitignore）
```

## 文章目录与详情页

### 目录格式

`post/` 下每个文件夹是一篇文章（`post/` 的内容在 `.gitignore` 里，不会提交）：

```text
post/
└── about_me/
    ├── mete.toml
    ├── article.md
    └── images/
        └── p.jpeg
```

`mete.toml`：

```toml
[mete]
title = "AboutShenEternity"
date = "2026-12-18"
summary = "自我介绍"
image = "./images/p.jpeg"   # 可选；不写就用 assets/profile_picture.jpeg
```

- `title` 必填；`date` / `summary` 可以为空。
- `image` 是相对文章文件夹的路径；文件不存在或读不到时回退头像。
- 也兼容 `[meta]` 表名。
- 列表按 `date` 倒序排列，日期相同按文件夹名排序。

`article.md` 是正文 Markdown。正文里的图片目前会显示成替代文字（alt），因为 Markdown 渲染器还没有接图片加载；封面图是单独处理的。

### 加载方式

- **桌面端**：从运行目录下的 `post/` 读取 `mete.toml`、`article.md` 和封面图。用 `cargo run` 时工作目录是项目根目录，所以直接可用。
- **Web 端**：`index.html` 里加了 `<link data-trunk rel="copy-dir" href="post" />`，`trunk build` 会把 `post/` 复制到 `dist/post/`；浏览器用 `fetch` 读取 `post/<slug>/...`。
- `build.rs` 在构建时扫描 `post/` 生成 slug 清单（浏览器不能列目录）。**新增 / 删除文章后需要重新构建**；`trunk serve` 如果没自动刷新，重启一下。

### 详情页

- 点击卡片里的「查看」打开详情。
- 桌面 / 平板：详情替换右侧文章列表面板，左侧关于我和上方横幅保留。
- 手机：详情占满整个屏幕。
- 左上角「← 返回」回到列表。
- 详情里的 Markdown 链接会在系统浏览器 / 新标签页打开。

### 赞助页

- 关于我面板（桌面）或关于我卡片（手机）上有「赞助」图标按钮，样式和 GitHub 图标按钮一致。
- 点击后赞助页占用文章面板的位置：桌面 / 平板替换右侧文章列表，手机占满屏幕；左上角「← 返回」退出。
- 赞助页和文章详情互斥：打开赞助会关闭正在看的文章，打开文章会关闭赞助。
- 赞助按钮图标在 `assets/sponsor_icon.svg`；二维码在 `assets/zz_wechat.png`（微信）和 `assets/zz_zfb.jpg`（支付宝），替换同名文件即可更新。
- 两张二维码会嵌入 wasm（约 300 KB），Web 端不需要额外 fetch；它们是 `include_bytes!` 编译进程序的，需要和代码一起提交。

## 响应式布局（PC / 手机）

界面会跟随窗口大小自动切换布局：拖动桌面窗口、缩放浏览器、手机横竖屏切换都会立即重新布局，不需要刷新，也不需要手动监听 resize。

### 断点

| 断点 | 宽度 | 布局 |
| --- | --- | --- |
| `Compact` | `< 640` | 手机单列：横幅 → 关于我横向卡片 → 文章列表 |
| `Medium` | `640 ~ 1024`，或高度 `< 560` | 双列，侧栏按窗口宽度取 280~360 |
| `Wide` | `>= 1024` | 双列，侧栏固定 400 |

断点集中在 `src/ui/responsive.rs`，想调整“手机 / 平板 / 桌面”的分界，只改这个文件。

### 实现方式

`App::view` 用 `iced::widget::responsive` 拿到当前可用空间，再交给 `Viewport`：

```rust
responsive(|size| {
    let viewport = Viewport::new(size);
    let page = self.home_page.view(viewport);
    // ...
})
```

组件不要自己监听窗口大小，而是把 `Viewport` 作为参数传进去，所有尺寸从断点里取：

```rust
pub fn view(&self, viewport: Viewport) -> Element<'_, Message> {
    let avatar = viewport.pick(200.0, 150.0, 120.0); // 宽屏 / 中屏 / 窄屏
    let top = viewport.pick_short(100.0, 8.0);        // 窗口偏矮时压缩
    // ...
}
```

### ArticleList 的列数

`src/ui/components/article_list.rs` 用 `Grid` 排列文章卡片：

- `Wide`（宽度 `>= 1024`）：2 列
- `Medium` / `Compact`：1 列
- 列表外层是 `scrollable`，长度不限，只在文章面板内部纵向滚动

卡片宽度由 Grid 单元格决定，`ArticleItem` 使用 `width(Fill)`，不要再写死 300px；否则窄屏会溢出、宽屏会留白。要调整“几列”的规则，只改 `ArticleList::view` 里的：

```rust
let columns = if viewport.is_wide() { 2 } else { 1 };
```

文章数据由 `src/content.rs` 异步加载；`ArticleList` 有 `Loading` / `Ready` / `Failed` 三种状态，空列表会显示“还没有文章”。

滚动条样式在 `src/ui/styles/scrollable.rs`：轨道是很淡的灰白，滑块用主题粉紫色，悬停 / 拖动时逐渐加深。要改颜色改 `ACCENT` / `SURFACE`，要改粗细改 `ArticleList::view` 里的 `Scrollbar::width / scroller_width / margin`。

### 后续加功能时的注意事项

1. **不要写死像素**。宽高、字号、间距优先用 `viewport.pick` / `viewport.pick_short`；如果必须写死，至少确认它在 320px 宽、390px 高的横屏窗口里也放得下。
2. **新组件的 `view` 接收 `Viewport`**。不要调用 `window::get_size` 或自己订阅 resize，否则会和顶层 `responsive` 的布局不同步。
3. **不要只想着“桌面 / 手机”两种尺寸**。除了 320~430px 的手机，还有 640px 左右的平板、800~1000px 的小窗口，以及高度只有 390px 的手机横屏。
4. **滚动放在面板内部**。文章列表、长文用 `scrollable` 包一层，并让内部内容按内容高度排布（`Length::Shrink` 或固定高度）；不要给 `scrollable` 的根内容设 `Fill` 高度，否则它会塌成 0：
   ```rust
   container(
       scrollable(column![/* 文章列表 */].width(Fill).spacing(12.0))
           .width(Fill)
           .height(Fill),
   )
   .style(styles::container::home_panel)
   ```
   `scrollable` 支持触摸拖动，手机可以直接滑。
5. **长文本要能换行**。把文字放在有宽度约束的容器里（例如 `row![text(...), space::horizontal().width(Fill)]`），不要放在没有宽度上限的 `Row` 中，否则窄屏会溢出。
6. **`responsive` 默认占满剩余空间**。把它嵌进 `Row` / `Column` 时，如果不想让它吃掉全部空间，用 `.width(...)` / `.height(...)` 明确尺寸；需要局部断点时可以在面板内部再包一层 `responsive`，它拿到的是该面板的可用空间。
7. **图片注意显存**。`assets/background.webp` 是 7360×4912，解码后约 144MB，手机上偏重；建议压到 2560 宽左右（`magick background.webp -resize 2560x background.webp`），显示时统一用 `ContentFit::Cover`。图标优先用 SVG。
8. **触控目标别太小**。按钮至少 40×40（当前图标按钮是 40~50），不要因为空间紧张缩到 24 以下。
9. **安全区已经处理**。`index.html` 用 `env(safe-area-inset-*)` 和 `100dvh` 处理刘海、圆角和手机地址栏；页面内容仍要保留 8~10px 内边距（现在由 `HomePage` 的 `padding` 统一处理）。
10. **Web 端没有 CSS 布局**。canvas 是整块绘制，CSS 媒体查询管不到里面的排版，断点必须在 Rust 里做；改 `index.html` 里 `canvas` 的尺寸会影响整个应用。
11. **不要在 `responsive` 闭包里做重活**。闭包在每次布局时执行，只做轻量的尺寸计算和组件组装；长列表交给 `scrollable`，不要在这里排序或解析大量数据。
12. **跨越断点时状态可能重置**。`Compact` 和 `Wide` 的控件树结构不同（`Row` ↔ `Column`），`scrollable` 的滚动位置等控件内部状态可能被重置；必须保留的状态要放在组件自己的数据里。
13. **桌面窗口最小尺寸**是 `360×480`（`src/ui/app.rs` 的 `min_size`）。如果新界面更小也能用，可以调低，但不建议低于 320。

### 本地验证

- 桌面：`cargo run`，拖动窗口边缘，重点看 360、640、1024 三个宽度，再压扁到高度 400 左右。
- Web：`trunk serve`，在浏览器 DevTools 的设备模拟里依次选 iPhone SE（320）、iPhone 14（390）、iPad（768），并切一次横屏。
- 手机上真正的浏览器地址栏会动态变化，`index.html` 已用 `100dvh` 跟随；如果内容被挡住，先检查这里。

## Web 端实现说明

- **渲染后端**：通过 iced 的 `webgl` 特性在浏览器中使用 WebGL2（wgpu 的 WebGL 后端）。浏览器需要支持 WebGL2。
- **字体**：浏览器没有桌面系统字体可用，因此 Web 端启用了 iced 的 `fira-sans` 特性内置字体。缺少该特性时画布会是空白的——这是排查“页面空白”问题时的第一检查点。
- **不要用通用族指定字体**：Web 端只有内置的 Fira Sans。像 `Font { weight: Bold, ..Default::default() }` 这样只给权重、族名留默认（`Family::SansSerif`）的写法，在浏览器里会解析到并不存在的系统字体，文字整段消失（桌面端有系统字体，看不出问题）。标题字体统一用 `src/ui/fonts.rs` 里的 `fonts::TITLE`，它会在 wasm 目标上显式指定 `Family::Name("Fira Sans")`。
- **中文字体**：Fira Sans 只有拉丁字形，浏览器里也没有系统字体可回退，中文会全部渲染成方框（tofu）。因此 Web 端通过 `iced::Settings::fonts` 随包加载 `assets/fonts/NotoSansSC-Regular-gb2312.otf`（Noto Sans CJK SC 的 GB2312 子集，约 3 MB），中文靠 cosmic-text 的字体回退绘制。加上约 1.4 MB 的背景图和 TOML 解析依赖，最终 wasm 约 12 MB。
- **重新生成中文字体子集**：GB2312 之外的生僻字（繁体、异体字、地名用字等）不在子集里，会显示成方框。需要时执行 `scripts/gen-cjk-subset.sh`（依赖 `python3` + `pip install fonttools` + 系统的 Noto Sans CJK），或直接改脚本里的字符集；生成的字体与现有文件逐字节一致，可放心重跑。
- **依赖拆分**：`tokio` 只在桌面端启用；`webgl`、`fira-sans` 只在 `wasm32` 目标启用，见 `Cargo.toml`。
- **体积优化**：`[profile.release]` 已开启 `opt-level = "z"`、`lto`、`strip`，wasm 约 12 MB（含 3 MB 中文字体子集、1.4 MB 背景图和 TOML 解析）。
- **网页图标**：`index.html` 用 `rel="icon"` / `rel="apple-touch-icon"` 指向 `favicon.png` / `apple-touch-icon.png`；这两个文件由 `scripts/gen-favicon.sh` 从头像生成，并通过 Trunk 的 `copy-file` 复制到 `dist` 根目录。换头像后重新运行脚本即可。
- **wasm-opt**：`index.html` 中使用 `data-wasm-opt="0"` 关闭了 trunk 的 wasm-opt 后处理。新版 Rust 生成的 Wasm 需要额外的 binaryen 特性开关才能通过校验，而 Cargo 的 release 配置已经完成了主要的体积优化。如果确实需要，可以自行安装 binaryen 并在构建前把 `wasm-opt` 放进 `PATH`，同时为校验加上 `--enable-bulk-memory` 等参数。
- **加载提示**：`index.html` 中有一个 `#loading` 遮罩，在 `TrunkApplicationStarted` 事件触发后自动移除。

## 常见问题

| 现象 | 原因 / 处理 |
| --- | --- |
| 页面空白，控制台无报错 | 检查是否启用了 `fira-sans` 特性；确认浏览器支持 WebGL2 |
| 中文显示成方框（tofu） | 说明用的是 Fira Sans 且没有可回退的中文字体；确认 `src/ui/app.rs` 里 `Settings { fonts: fonts::bundled_fonts(), .. }` 仍然生效，或该字不在 GB2312 子集内 |
| `trunk build` 报 `running wasm-opt` 失败 | 确认 `index.html` 中保留了 `data-wasm-opt="0"` |
| 资源 404 | 检查部署路径与 `Trunk.toml` 的 `public_url` 是否一致 |
| `cargo run` 编译失败提示找不到 `iced` | 确认 `Cargo.toml` 中 `[dependencies]` 与 wasm 目标下都声明了 `iced` |
