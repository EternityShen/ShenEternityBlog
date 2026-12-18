use std::env;
use std::fs;
use std::path::Path;

/// 扫描 `post/` 下的文章文件夹，生成一个 slug 清单。
///
/// 浏览器无法列目录，所以 Web 端需要这份构建时清单来决定要 fetch 哪些
/// `post/<slug>/mete.toml`。桌面端也复用同一份清单，保证两端文章一致。
fn main() {
    let post = Path::new("post");

    if post.is_dir() {
        println!("cargo:rerun-if-changed=post");
    }

    let mut slugs = Vec::new();

    if let Ok(entries) = fs::read_dir(post) {
        for entry in entries.flatten() {
            let path = entry.path();

            if !path.is_dir() {
                continue;
            }

            let meta = path.join("mete.toml");

            if !meta.is_file() {
                continue;
            }

            let slug = entry.file_name().to_string_lossy().into_owned();
            slugs.push(slug);

            println!("cargo:rerun-if-changed={}", meta.display());

            let article = path.join("article.md");

            if article.is_file() {
                println!("cargo:rerun-if-changed={}", article.display());
            }

            let images = path.join("images");

            if images.is_dir() {
                println!("cargo:rerun-if-changed={}", images.display());
            }
        }
    }

    slugs.sort();

    let mut generated = String::from("pub const ARTICLE_SLUGS: &[&str] = &[\n");

    for slug in &slugs {
        generated.push_str(&format!("    {slug:?},\n"));
    }

    generated.push_str("];\n");

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR 未设置");
    let destination = Path::new(&out_dir).join("articles.rs");

    fs::write(&destination, generated).expect("写入 articles.rs 失败");
}
