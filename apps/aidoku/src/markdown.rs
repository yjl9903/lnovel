use crate::urls::image_url;
use aidoku::{
    Result,
    alloc::String,
    imports::html::{Element, Html, Kind},
    prelude::*,
};

fn escape_text(text: &str, out: &mut String) {
    for ch in text.chars() {
        if "\\`*_[]<>#!|~".contains(ch) {
            out.push('\\');
        }
        out.push(ch);
    }
}

fn render_children(parent: &Element, out: &mut String) -> Result<()> {
    // Use element descriptors for attributes and child nodes for mixed text order.
    let mut elements = parent.children();
    for node in parent.child_nodes() {
        match node.kind() {
            Kind::TextNode => escape_text(&node.text().unwrap_or_default(), out),
            Kind::Element => {
                let element = elements.next().ok_or_else(|| error!("无法解析章节元素"))?;
                render_element(element, out)?;
            }
            _ => {}
        }
    }
    Ok(())
}

fn render_element(element: Element, out: &mut String) -> Result<()> {
    let tag = element.tag_name().unwrap_or_default();
    let (open, close) = match tag.as_str() {
        "script" | "style" | "template" | "rp" => return Ok(()),
        "p" | "div" | "blockquote" | "li" | "h1" | "h2" | "h3" => ("\n\n", "\n\n"),
        "br" => ("  \n", ""),
        "strong" | "b" => ("**", "**"),
        "em" | "i" => ("*", "*"),
        "rt" => ("（", "）"),
        "img" => {
            let Some(url) = ["data-src", "data-original", "src"]
                .into_iter()
                .find_map(|attr| element.attr(attr).as_deref().and_then(image_url))
            else {
                return Ok(());
            };
            let url = url
                .replace(' ', "%20")
                .replace('(', "%28")
                .replace(')', "%29")
                .replace('<', "%3C")
                .replace('>', "%3E");
            out.push_str("\n\n![");
            escape_text(&element.attr("alt").unwrap_or_default(), out);
            out.push_str("](");
            out.push_str(&url);
            out.push_str(")\n\n");
            return Ok(());
        }
        _ => ("", ""),
    };
    out.push_str(open);
    render_children(&element, out)?;
    out.push_str(close);
    Ok(())
}

pub(super) fn chapter(html: &str) -> Result<String> {
    let body = Html::parse(html)?
        .select_first("body")
        .ok_or_else(|| error!("无法读取章节正文"))?;
    let mut rendered = String::new();
    render_children(&body, &mut rendered)?;
    let mut result = String::new();
    let mut paragraph_break = false;
    for line in rendered.trim().lines() {
        if line.trim().is_empty() {
            paragraph_break = true;
            continue;
        }
        if !result.is_empty() {
            result.push_str(if paragraph_break { "\n\n" } else { "\n" });
        }
        result.push_str(line);
        paragraph_break = false;
    }
    if result.is_empty() {
        bail!("章节正文尚不可用，请稍后重试");
    }
    Ok(result)
}
