//! 文章数据加载。
//!
//! 每篇文章是 `post/<slug>/` 下的一个文件夹：
//!
//! ```text
//! post/
//! └── hello_world/
//!     ├── mete.toml      # [mete] title/date/summary/image
//!     ├── article.md     # 正文 Markdown
//!     └── images/        # 可选，封面和正文图片
//! ```
//!
//! 浏览器无法列目录，所以文章 slug 清单由 `build.rs` 在构建时扫描生成；
//! 桌面端读本地文件，Web 端用 `fetch` 读取 `post/` 下的静态资源。

#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

use iced::widget::image;
use serde::Deserialize;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen_futures::JsFuture;

mod manifest {
    include!(concat!(env!("OUT_DIR"), "/articles.rs"));
}

#[derive(Debug, Clone, Deserialize)]
struct MetaFile {
    #[serde(default)]
    mete: Option<Meta>,
    /// 兼容写成 `[meta]` 的情况。
    #[serde(default)]
    meta: Option<Meta>,
}

#[derive(Debug, Clone, Deserialize)]
struct Meta {
    title: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    date: String,
    /// 相对文章目录的封面路径，例如 `./images/cover.jpeg`。
    #[serde(default)]
    image: Option<String>,
}

/// 一篇文章的展示数据。
pub struct Article {
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub date: String,
    pub cover: image::Handle,
    pub markdown: String,
}

/// 没有自定义封面时使用头像。
const DEFAULT_COVER: &[u8] = include_bytes!("../assets/profile_picture.jpeg");

fn default_cover() -> image::Handle {
    image::Handle::from_bytes(DEFAULT_COVER.to_vec())
}

/// 加载所有文章，按日期倒序排列。
pub async fn load_articles() -> Result<Vec<Article>, String> {
    #[cfg(target_arch = "wasm32")]
    let mut articles = load_web().await?;

    #[cfg(not(target_arch = "wasm32"))]
    let mut articles = load_native().await?;

    articles.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.slug.cmp(&b.slug)));

    Ok(articles)
}

fn parse_meta(slug: &str, text: &str) -> Result<Meta, String> {
    let file: MetaFile =
        toml::from_str(text).map_err(|error| format!("{slug}/mete.toml 解析失败：{error}"))?;

    file.mete
        .or(file.meta)
        .ok_or_else(|| format!("{slug}/mete.toml 缺少 [mete] 表"))
}

fn normalize_image(path: &str) -> String {
    path.trim_start_matches("./")
        .trim_start_matches('/')
        .replace('\\', "/")
}

#[cfg(not(target_arch = "wasm32"))]
async fn load_native() -> Result<Vec<Article>, String> {
    let mut articles = Vec::new();

    for slug in manifest::ARTICLE_SLUGS {
        let directory = PathBuf::from("post").join(slug);
        let meta_path = directory.join("mete.toml");

        let meta_text = tokio::fs::read_to_string(&meta_path)
            .await
            .map_err(|error| format!("读取 {} 失败：{error}", meta_path.display()))?;
        let meta = parse_meta(slug, &meta_text)?;

        let markdown = tokio::fs::read_to_string(directory.join("article.md"))
            .await
            .unwrap_or_default();

        let cover = match meta.image.as_deref() {
            Some(relative) => {
                let path = directory.join(normalize_image(relative));

                match tokio::fs::read(&path).await {
                    Ok(bytes) => image::Handle::from_bytes(bytes),
                    Err(_) => default_cover(),
                }
            }
            None => default_cover(),
        };

        articles.push(Article {
            slug: (*slug).to_string(),
            title: meta.title,
            summary: meta.summary,
            date: meta.date,
            cover,
            markdown,
        });
    }

    Ok(articles)
}

#[cfg(target_arch = "wasm32")]
async fn load_web() -> Result<Vec<Article>, String> {
    let mut articles = Vec::new();

    for slug in manifest::ARTICLE_SLUGS {
        let base = format!("post/{}", encode_path(slug));
        let meta_text = fetch_text(&format!("{base}/mete.toml")).await?;
        let meta = parse_meta(slug, &meta_text)?;

        let markdown = fetch_text(&format!("{base}/article.md"))
            .await
            .unwrap_or_default();

        let cover = match meta.image.as_deref() {
            Some(relative) => {
                let url = format!("{base}/{}", encode_path(&normalize_image(relative)));

                match fetch_bytes(&url).await {
                    Ok(bytes) => image::Handle::from_bytes(bytes),
                    Err(_) => default_cover(),
                }
            }
            None => default_cover(),
        };

        articles.push(Article {
            slug: (*slug).to_string(),
            title: meta.title,
            summary: meta.summary,
            date: meta.date,
            cover,
            markdown,
        });
    }

    Ok(articles)
}

#[cfg(target_arch = "wasm32")]
fn encode_path(path: &str) -> String {
    path.split('/')
        .map(|segment| {
            js_sys::encode_uri_component(segment)
                .as_string()
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join("/")
}

#[cfg(target_arch = "wasm32")]
async fn fetch(url: &str) -> Result<web_sys::Response, String> {
    let window = web_sys::window().ok_or_else(|| "当前环境没有 window".to_string())?;

    let value = JsFuture::from(window.fetch_with_str(url))
        .await
        .map_err(|_| format!("请求 {url} 失败（网络错误或路径不存在）"))?;

    let response: web_sys::Response = value
        .dyn_into()
        .map_err(|_| format!("请求 {url} 返回了意外的响应类型"))?;

    if !response.ok() {
        return Err(format!("请求 {url} 失败：HTTP {}", response.status()));
    }

    Ok(response)
}

#[cfg(target_arch = "wasm32")]
async fn fetch_text(url: &str) -> Result<String, String> {
    let response = fetch(url).await?;
    let promise = response
        .text()
        .map_err(|_| format!("读取 {url} 的文本失败"))?;
    let value = JsFuture::from(promise)
        .await
        .map_err(|_| format!("读取 {url} 的文本失败"))?;

    value
        .as_string()
        .ok_or_else(|| format!("{url} 不是 UTF-8 文本"))
}

#[cfg(target_arch = "wasm32")]
async fn fetch_bytes(url: &str) -> Result<Vec<u8>, String> {
    let response = fetch(url).await?;
    let promise = response
        .array_buffer()
        .map_err(|_| format!("读取 {url} 的二进制内容失败"))?;
    let value = JsFuture::from(promise)
        .await
        .map_err(|_| format!("读取 {url} 的二进制内容失败"))?;

    Ok(js_sys::Uint8Array::new(&value).to_vec())
}
