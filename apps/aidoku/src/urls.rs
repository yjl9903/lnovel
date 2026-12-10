use aidoku::{alloc::String, prelude::format};

pub(super) const ORIGIN: &str = "https://lnovel.animes.garden";

// Stored proxy links may reference a previous deployment. Reuse the current
// origin for known proxy paths, and keep other absolute HTTP(S) image URLs.
pub(super) fn image_url(src: &str) -> Option<String> {
    let src = src.trim();
    let network_path = src.strip_prefix("//");
    let absolute = src
        .strip_prefix("https://")
        .or_else(|| src.strip_prefix("http://"));
    let (host, path) = match absolute.or(network_path) {
        Some(rest) => {
            let split = rest.find('/')?;
            if split == 0 {
                return None;
            }
            (&rest[..split], &rest[split..])
        }
        None => ("", src),
    };
    if path.starts_with("/bili/files/") || path.starts_with("/bili/img3/") {
        Some(format!("{ORIGIN}{path}"))
    } else if path.starts_with("/files/") && (host.is_empty() || host == "www.linovelib.com") {
        Some(format!("{ORIGIN}/bili{path}"))
    } else if host == "img3.readpai.com" {
        Some(format!("{ORIGIN}/bili/img3{path}"))
    } else if network_path.is_some() {
        Some(format!("https:{src}"))
    } else {
        absolute
            .filter(|_| !host.is_empty())
            .map(|_| String::from(src))
    }
}
