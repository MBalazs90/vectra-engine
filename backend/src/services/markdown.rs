use pulldown_cmark::{Options, Parser, html};

/// Convert markdown to clean semantic HTML.
///
/// Supports standard markdown plus custom block syntax:
///
/// **Q&A block** — renders as `<dl>`:
/// ```markdown
/// :::qa
/// Q: What is Rust?
/// A: A systems programming language.
///
/// Q: Is it fast?
/// A: Very fast.
/// :::
/// ```
///
/// **Summary box** — renders as `<aside>`:
/// ```markdown
/// :::summary
/// Key takeaways from this article.
/// :::
/// ```
///
/// **Key-value / definition list** — renders as `<dl>`:
/// ```markdown
/// :::dl
/// Term one
/// : Definition of term one.
///
/// Term two
/// : Definition of term two.
/// :::
/// ```
#[allow(dead_code)]
pub fn markdown_to_html(markdown: &str) -> String {
    markdown_to_html_with_upload_dir(markdown, None, None)
}

/// Convert markdown to HTML.
///
/// - `upload_dir`: if set, checks for WebP/AVIF variants on disk → `<picture>` elements.
/// - `cdn_base`: if set (e.g. `"https://cdn.example.com"`), all `/uploads/` paths
///   are rewritten to CDN URLs. Otherwise they stay as local paths.
///
/// All images get `loading="lazy" decoding="async"` regardless.
pub fn markdown_to_html_with_upload_dir(
    markdown: &str,
    upload_dir: Option<&std::path::Path>,
    cdn_base: Option<&str>,
) -> String {
    // Pre-process custom fenced blocks before pulldown-cmark
    let preprocessed = preprocess_custom_blocks(markdown);

    let options = Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_HEADING_ATTRIBUTES;
    let parser = Parser::new_ext(&preprocessed, options);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);

    // Post-process: enhance <img> tags
    enhance_images(&html_output, upload_dir, cdn_base)
}

/// Replace `<img src="..." alt="...">` with `<picture>` containing WebP/AVIF
/// `<source>` elements, plus `loading="lazy"` and `decoding="async"`.
/// When `cdn_base` is set, `/uploads/` paths are rewritten to CDN URLs.
fn enhance_images(
    html: &str,
    upload_dir: Option<&std::path::Path>,
    cdn_base: Option<&str>,
) -> String {
    let mut result = String::with_capacity(html.len());
    let mut remaining = html;

    // Helper: prefix a /uploads/ path with the CDN origin when configured
    let cdn = |path: &str| -> String {
        match cdn_base {
            Some(base) if path.starts_with("/uploads/") => format!("{base}{path}"),
            _ => path.to_string(),
        }
    };

    while let Some(img_start) = remaining.find("<img ") {
        result.push_str(&remaining[..img_start]);

        let after_tag = &remaining[img_start..];
        let img_end = after_tag.find('>').map(|i| i + 1);
        if img_end.is_none() {
            result.push_str(after_tag);
            break;
        }
        let img_end = img_end.unwrap();
        let img_tag = &after_tag[..img_end];
        remaining = &after_tag[img_end..];

        let src = extract_attr(img_tag, "src").unwrap_or_default();
        let alt = extract_attr(img_tag, "alt").unwrap_or_default();

        // Uploaded image — try to add <picture> with optimized variants
        if src.starts_with("/uploads/") {
            let filename = src.trim_start_matches("/uploads/");
            let stem = std::path::Path::new(filename)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("");

            let has_webp = upload_dir
                .map(|d| d.join(format!("{stem}.webp")).exists())
                .unwrap_or(false);
            let has_avif = upload_dir
                .map(|d| d.join(format!("{stem}.avif")).exists())
                .unwrap_or(false);

            if has_webp || has_avif {
                result.push_str("<picture>");
                if has_avif {
                    let avif_url = cdn(&format!("/uploads/{stem}.avif"));
                    result.push_str(&format!(
                        "<source srcset=\"{avif_url}\" type=\"image/avif\">"
                    ));
                }
                if has_webp {
                    let webp_url = cdn(&format!("/uploads/{stem}.webp"));
                    result.push_str(&format!(
                        "<source srcset=\"{webp_url}\" type=\"image/webp\">"
                    ));
                }
                let img_url = cdn(&src);
                result.push_str(&format!(
                    "<img src=\"{img_url}\" alt=\"{alt}\" loading=\"lazy\" decoding=\"async\">"
                ));
                result.push_str("</picture>");
                continue;
            }

            // No variants but still an upload — rewrite to CDN + lazy load
            let img_url = cdn(&src);
            result.push_str(&format!(
                "<img src=\"{img_url}\" alt=\"{alt}\" loading=\"lazy\" decoding=\"async\">"
            ));
            continue;
        }

        // External image — just add lazy loading
        if img_tag.contains("loading=") {
            result.push_str(img_tag);
        } else {
            let insert_pos = img_tag.len() - if img_tag.ends_with("/>") { 2 } else { 1 };
            result.push_str(&img_tag[..insert_pos]);
            result.push_str(" loading=\"lazy\" decoding=\"async\"");
            result.push_str(&img_tag[insert_pos..]);
        }
    }

    result.push_str(remaining);
    result
}

/// Extract an attribute value from an HTML tag string.
fn extract_attr(tag: &str, attr: &str) -> Option<String> {
    let pattern = format!("{attr}=\"");
    let start = tag.find(&pattern)? + pattern.len();
    let end = tag[start..].find('"')? + start;
    Some(tag[start..end].to_string())
}

/// Escape HTML special characters to prevent XSS.
fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

/// Sanitize a class name: allow only alphanumerics and hyphens.
fn sanitize_class(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
        .collect()
}

/// Extract custom `:::type ... :::` blocks and convert them to raw HTML
/// that pulldown-cmark will pass through untouched.
fn preprocess_custom_blocks(markdown: &str) -> String {
    let mut output = String::with_capacity(markdown.len());
    let mut lines = markdown.lines().peekable();

    while let Some(line) = lines.next() {
        let trimmed = line.trim();

        if let Some(block_type) = trimmed.strip_prefix(":::").map(|s| s.trim()) {
            if block_type.is_empty() {
                // Stray closing fence outside a block — pass through
                output.push_str(line);
                output.push('\n');
                continue;
            }

            // Collect block body until closing `:::`
            let mut body = Vec::new();
            for inner in lines.by_ref() {
                if inner.trim() == ":::" {
                    break;
                }
                body.push(inner);
            }

            let rendered = match block_type {
                "qa" => render_qa_block(&body),
                "summary" => render_summary_block(&body),
                "dl" => render_dl_block(&body),
                "note" => render_note_block(&body),
                other => render_generic_aside(&body, other),
            };

            // Wrap in blank lines so pulldown-cmark treats it as raw HTML
            output.push('\n');
            output.push_str(&rendered);
            output.push_str("\n\n");
        } else {
            output.push_str(line);
            output.push('\n');
        }
    }

    output
}

/// ```
/// Q: What is X?
/// A: X is Y.
/// ```
/// → `<dl><dt>What is X?</dt><dd>X is Y.</dd></dl>`
fn render_qa_block(lines: &[&str]) -> String {
    let mut html = String::from("<dl>\n");
    let mut current_q: Option<String> = None;
    let mut current_a = String::new();

    for line in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if let Some(q) = current_q.take() {
                html.push_str(&format!("<dt>{}</dt>\n", escape_html(&q)));
                if !current_a.is_empty() {
                    html.push_str(&format!("<dd>{}</dd>\n", escape_html(current_a.trim())));
                    current_a.clear();
                }
            }
            continue;
        }

        if let Some(question) = trimmed
            .strip_prefix("Q:")
            .or_else(|| trimmed.strip_prefix("q:"))
        {
            if let Some(q) = current_q.take() {
                html.push_str(&format!("<dt>{}</dt>\n", escape_html(&q)));
                if !current_a.is_empty() {
                    html.push_str(&format!("<dd>{}</dd>\n", escape_html(current_a.trim())));
                    current_a.clear();
                }
            }
            current_q = Some(question.trim().to_string());
        } else if let Some(answer) = trimmed
            .strip_prefix("A:")
            .or_else(|| trimmed.strip_prefix("a:"))
        {
            if !current_a.is_empty() {
                current_a.push(' ');
            }
            current_a.push_str(answer.trim());
        } else {
            // Continuation line
            if !current_a.is_empty() || current_q.is_some() {
                current_a.push(' ');
                current_a.push_str(trimmed);
            }
        }
    }

    // Flush final pair
    if let Some(q) = current_q {
        html.push_str(&format!("<dt>{}</dt>\n", escape_html(&q)));
        if !current_a.is_empty() {
            html.push_str(&format!("<dd>{}</dd>\n", escape_html(current_a.trim())));
        }
    }

    html.push_str("</dl>");
    html
}

/// :::summary → `<aside class="summary"><p>...</p></aside>`
fn render_summary_block(lines: &[&str]) -> String {
    let mut html = String::from("<aside class=\"summary\">\n");

    let mut para = String::new();
    for line in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if !para.is_empty() {
                html.push_str(&format!("<p>{}</p>\n", escape_html(&para)));
                para.clear();
            }
        } else {
            if !para.is_empty() {
                para.push(' ');
            }
            para.push_str(trimmed);
        }
    }
    if !para.is_empty() {
        html.push_str(&format!("<p>{}</p>\n", escape_html(&para)));
    }

    html.push_str("</aside>");
    html
}

/// ```
/// Term
/// : Definition text
/// ```
/// → `<dl><dt>Term</dt><dd>Definition text</dd></dl>`
fn render_dl_block(lines: &[&str]) -> String {
    let mut html = String::from("<dl>\n");
    let mut current_term: Option<String> = None;
    let mut current_def = String::new();

    for line in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if let Some(term) = current_term.take() {
                html.push_str(&format!("<dt>{}</dt>\n", escape_html(&term)));
                if !current_def.is_empty() {
                    html.push_str(&format!("<dd>{}</dd>\n", escape_html(current_def.trim())));
                    current_def.clear();
                }
            }
            continue;
        }

        if let Some(def) = trimmed.strip_prefix(": ") {
            if !current_def.is_empty() {
                current_def.push(' ');
            }
            current_def.push_str(def);
        } else {
            // Flush previous
            if let Some(term) = current_term.take() {
                html.push_str(&format!("<dt>{}</dt>\n", escape_html(&term)));
                if !current_def.is_empty() {
                    html.push_str(&format!("<dd>{}</dd>\n", escape_html(current_def.trim())));
                    current_def.clear();
                }
            }
            current_term = Some(trimmed.to_string());
        }
    }

    if let Some(term) = current_term {
        html.push_str(&format!("<dt>{}</dt>\n", escape_html(&term)));
        if !current_def.is_empty() {
            html.push_str(&format!("<dd>{}</dd>\n", escape_html(current_def.trim())));
        }
    }

    html.push_str("</dl>");
    html
}

/// :::note → `<aside class="note"><p>...</p></aside>`
fn render_note_block(lines: &[&str]) -> String {
    let mut html = String::from("<aside class=\"note\">\n");

    let mut para = String::new();
    for line in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if !para.is_empty() {
                html.push_str(&format!("<p>{}</p>\n", escape_html(&para)));
                para.clear();
            }
        } else {
            if !para.is_empty() {
                para.push(' ');
            }
            para.push_str(trimmed);
        }
    }
    if !para.is_empty() {
        html.push_str(&format!("<p>{}</p>\n", escape_html(&para)));
    }

    html.push_str("</aside>");
    html
}

/// Fallback: any unknown `:::whatever` → `<aside class="whatever">`
fn render_generic_aside(lines: &[&str], class: &str) -> String {
    let safe_class = sanitize_class(class);
    let mut html = format!("<aside class=\"{safe_class}\">\n");

    let mut para = String::new();
    for line in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if !para.is_empty() {
                html.push_str(&format!("<p>{}</p>\n", escape_html(&para)));
                para.clear();
            }
        } else {
            if !para.is_empty() {
                para.push(' ');
            }
            para.push_str(trimmed);
        }
    }
    if !para.is_empty() {
        html.push_str(&format!("<p>{}</p>\n", escape_html(&para)));
    }

    html.push_str("</aside>");
    html
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_markdown() {
        let html = markdown_to_html("# Hello\n\nWorld");
        assert!(html.contains("<h1>Hello</h1>"));
        assert!(html.contains("<p>World</p>"));
    }

    #[test]
    fn lists_render_clean() {
        let html = markdown_to_html("- one\n- two\n- three");
        assert!(html.contains("<ul>"));
        assert!(html.contains("<li>one</li>"));
        assert!(!html.contains("<div>"));
    }

    #[test]
    fn ordered_list() {
        let html = markdown_to_html("1. first\n2. second");
        assert!(html.contains("<ol>"));
        assert!(html.contains("<li>first</li>"));
    }

    #[test]
    fn qa_block() {
        let md = ":::qa\nQ: What is Rust?\nA: A systems language.\n\nQ: Is it fast?\nA: Very.\n:::";
        let html = markdown_to_html(md);
        assert!(html.contains("<dl>"));
        assert!(html.contains("<dt>What is Rust?</dt>"));
        assert!(html.contains("<dd>A systems language.</dd>"));
        assert!(html.contains("<dt>Is it fast?</dt>"));
        assert!(html.contains("<dd>Very.</dd>"));
        assert!(html.contains("</dl>"));
        assert!(!html.contains("<div>"));
    }

    #[test]
    fn summary_block() {
        let md = ":::summary\nThis is the key takeaway.\n:::";
        let html = markdown_to_html(md);
        assert!(html.contains("<aside class=\"summary\">"));
        assert!(html.contains("<p>This is the key takeaway.</p>"));
        assert!(html.contains("</aside>"));
    }

    #[test]
    fn dl_block() {
        let md =
            ":::dl\nRust\n: A systems programming language.\n\nGo\n: A language by Google.\n:::";
        let html = markdown_to_html(md);
        assert!(html.contains("<dl>"));
        assert!(html.contains("<dt>Rust</dt>"));
        assert!(html.contains("<dd>A systems programming language.</dd>"));
        assert!(html.contains("<dt>Go</dt>"));
        assert!(!html.contains("<div>"));
    }

    #[test]
    fn note_block() {
        let md = ":::note\nRemember to update your dependencies.\n:::";
        let html = markdown_to_html(md);
        assert!(html.contains("<aside class=\"note\">"));
        assert!(html.contains("<p>Remember to update your dependencies.</p>"));
    }

    #[test]
    fn mixed_content() {
        let md =
            "# Title\n\nSome text.\n\n:::summary\nKey point.\n:::\n\n- bullet one\n- bullet two\n";
        let html = markdown_to_html(md);
        assert!(html.contains("<h1>"));
        assert!(html.contains("<aside class=\"summary\">"));
        assert!(html.contains("<ul>"));
        assert!(html.contains("<li>"));
    }

    #[test]
    fn images_get_lazy_loading() {
        let md = "![photo](https://example.com/photo.jpg)";
        let html = markdown_to_html(md);
        assert!(html.contains("loading=\"lazy\""));
        assert!(html.contains("decoding=\"async\""));
        assert!(!html.contains("<div>"));
    }

    #[test]
    fn uploaded_images_get_picture_element() {
        // Create a temp dir with a fake webp file
        let dir = std::env::temp_dir().join("test_uploads_picture");
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("abc123.webp"), b"fake");
        let _ = std::fs::write(dir.join("abc123.avif"), b"fake");

        let md = "![alt text](/uploads/abc123.jpg)";
        let html = markdown_to_html_with_upload_dir(md, Some(&dir), None);
        assert!(html.contains("<picture>"));
        assert!(html.contains("<source srcset=\"/uploads/abc123.avif\" type=\"image/avif\">"));
        assert!(html.contains("<source srcset=\"/uploads/abc123.webp\" type=\"image/webp\">"));
        assert!(html.contains("loading=\"lazy\""));
        assert!(html.contains("decoding=\"async\""));
        assert!(html.contains("</picture>"));
        // No wrapper divs
        assert!(!html.contains("<div>"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn uploaded_images_webp_only() {
        let dir = std::env::temp_dir().join("test_uploads_webp_only");
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("xyz789.webp"), b"fake");

        let md = "![pic](/uploads/xyz789.png)";
        let html = markdown_to_html_with_upload_dir(md, Some(&dir), None);
        assert!(html.contains("<picture>"));
        assert!(html.contains("type=\"image/webp\""));
        assert!(!html.contains("type=\"image/avif\""));
        assert!(html.contains("loading=\"lazy\""));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cdn_rewrites_upload_urls() {
        let dir = std::env::temp_dir().join("test_uploads_cdn");
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("img1.webp"), b"fake");
        let _ = std::fs::write(dir.join("img1.avif"), b"fake");

        let md = "![photo](/uploads/img1.jpg)";
        let html =
            markdown_to_html_with_upload_dir(md, Some(&dir), Some("https://cdn.example.com"));

        assert!(html.contains("<picture>"));
        assert!(html.contains("srcset=\"https://cdn.example.com/uploads/img1.avif\""));
        assert!(html.contains("srcset=\"https://cdn.example.com/uploads/img1.webp\""));
        assert!(html.contains("src=\"https://cdn.example.com/uploads/img1.jpg\""));
        assert!(html.contains("loading=\"lazy\""));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cdn_rewrites_without_variants() {
        let md = "![photo](/uploads/novar.jpg)";
        let html = markdown_to_html_with_upload_dir(md, None, Some("https://cdn.example.com"));

        assert!(html.contains("src=\"https://cdn.example.com/uploads/novar.jpg\""));
        assert!(html.contains("loading=\"lazy\""));
        assert!(!html.contains("<picture>"));
    }

    #[test]
    fn external_images_not_rewritten_by_cdn() {
        let md = "![ext](https://other.com/img.jpg)";
        let html = markdown_to_html_with_upload_dir(md, None, Some("https://cdn.example.com"));

        assert!(html.contains("src=\"https://other.com/img.jpg\""));
        assert!(!html.contains("cdn.example.com"));
    }

    #[test]
    fn xss_in_qa_block_is_escaped() {
        let md = ":::qa\nQ: <script>alert('xss')</script>\nA: <img src=x onerror=alert(1)>\n:::";
        let html = markdown_to_html(md);
        // Raw tags must be escaped — no executable HTML
        assert!(!html.contains("<script>"), "raw <script> tag found");
        assert!(!html.contains("<img src=x"), "raw <img> tag found");
        assert!(html.contains("&lt;script&gt;"));
        assert!(html.contains("&lt;img"));
    }

    #[test]
    fn xss_in_summary_block_is_escaped() {
        let md = ":::summary\n<b onmouseover=alert(1)>hover me</b>\n:::";
        let html = markdown_to_html(md);
        assert!(
            !html.contains("<b onmouseover"),
            "raw <b> with event handler found"
        );
        assert!(html.contains("&lt;b"));
    }

    #[test]
    fn xss_in_generic_aside_class_is_sanitized() {
        let md = ":::\" onload=\"alert(1)\nContent\n:::";
        let html = markdown_to_html(md);
        // The class attribute must not contain quotes or event handlers
        assert!(
            !html.contains("onload="),
            "onload attribute injected into class"
        );
        assert!(!html.contains("class=\"\""), "empty class from injection");
    }

    #[test]
    fn xss_in_dl_block_is_escaped() {
        let md = ":::dl\n<script>bad</script>\n: <img src=x onerror=alert(1)>\n:::";
        let html = markdown_to_html(md);
        assert!(!html.contains("<script>"), "raw <script> tag found");
        assert!(!html.contains("<img src=x"), "raw <img> tag found");
    }
}
