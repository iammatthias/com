use std::collections::HashMap;

use serde::Deserialize;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Index {
    pub sections: Vec<Section>,
    pub items: Vec<Item>,
    pub feed: Vec<FeedRef>,
    pub elsewhere: Vec<Link>,
    pub menu: Vec<MenuGroup>,
    pub latest_feed: Vec<Post>,
    pub glass_pick: Option<GlassPick>,
    pub intro: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Timeline {
    pub items: Vec<TimelineItem>,
    pub page: u32,
    pub pages: u32,
    pub total: u32,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct TimelineItem {
    pub title: String,
    pub href: String,
    pub kind: String,
    pub at: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct MenuGroup {
    pub group: String,
    pub links: Vec<Link>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct GlassPick {
    pub href: String,
    pub image: String,
    pub width: Option<f32>,
    pub height: Option<f32>,
    #[serde(rename = "prominentColor")]
    pub prominent_color: Option<String>,
    pub caption: GlassCaption,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct GlassCaption {
    pub title: Option<String>,
    pub series: Option<String>,
    pub equipment: Option<String>,
    pub settings: Option<String>,
    pub date: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Section {
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub count: u32,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Item {
    pub title: String,
    pub href: String,
    pub section: String,
    pub published_at: Option<String>,
    pub excerpt: Option<String>,
    pub tags: Vec<String>,
    pub cid: Option<String>,
    #[serde(skip)]
    pub lower: Option<(String, Vec<String>)>,
}

impl Index {
    pub fn prepare_search(&mut self) {
        for i in &mut self.items {
            i.lower = Some((
                i.title.to_lowercase(),
                i.tags.iter().map(|t| t.to_lowercase()).collect(),
            ));
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FeedRef {
    pub rkey: String,
    pub href: String,
    pub excerpt: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Link {
    pub label: String,
    pub href: String,
    pub username: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SectionRef {
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub count: u32,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Media {
    pub mime: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub dominant_color: Option<String>,
    pub blurhash: Option<String>,
    pub thumb_cid: Option<String>,
}

impl Media {
    pub fn aspect(&self) -> f32 {
        self.known_aspect().unwrap_or(4.0 / 3.0)
    }

    pub fn known_aspect(&self) -> Option<f32> {
        match (self.width, self.height) {
            (Some(w), Some(h)) if w > 0 && h > 0 => Some(w as f32 / h as f32),
            _ => None,
        }
    }

    pub fn is_video(&self) -> bool {
        self.mime.starts_with("video/")
    }

    pub fn is_audio(&self) -> bool {
        self.mime.starts_with("audio/")
    }

    pub fn is_raster(&self) -> bool {
        self.mime.starts_with("image/") && self.mime != "image/svg+xml" && self.mime != "image/gif"
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SeriesLayout {
    #[default]
    Grid,
    Flow,
    Triptych,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Series {
    pub title: Option<String>,
    pub body: String,
    pub layout: SeriesLayout,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LinkKind {
    Live,
    Demo,
    App,
    Source,
    Package,
    Docs,
    Paper,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ProjectLink {
    pub kind: LinkKind,
    pub href: String,
    pub destination: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LinkGroup {
    #[serde(default)]
    pub project: Option<String>,
    pub links: Vec<ProjectLink>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Cta {
    pub kind: LinkKind,
    pub href: String,
    pub text: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Links {
    #[serde(default)]
    pub cta: Option<Cta>,
    pub groups: Vec<LinkGroup>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Doc {
    pub title: String,
    pub section: SectionRef,
    pub rkey: String,
    pub cid: String,
    pub href: String,
    pub published_at: Option<String>,
    pub updated_at: Option<String>,
    pub tags: Vec<String>,
    pub description: Option<String>,
    pub reading_minutes: Option<u32>,
    pub markdown: String,
    pub links: Option<Links>,
    pub media: HashMap<String, Media>,
    pub series: HashMap<String, Series>,
    pub related: Vec<RelatedRef>,
    pub prev: Option<RelatedRef>,
    pub next: Option<RelatedRef>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
#[serde(rename_all = "camelCase")]
pub struct RelatedRef {
    pub title: String,
    pub href: String,
    pub section: Option<String>,
    pub description: Option<String>,
    pub published_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Post {
    pub rkey: String,
    pub cid: String,
    pub href: String,
    pub body: String,
    pub created_at: String,
    pub updated_at: Option<String>,
    pub tags: Vec<String>,
    pub media: HashMap<String, Media>,
    pub series: HashMap<String, Series>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct TagCount {
    pub tag: String,
    pub count: u32,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Paging {
    pub page: u32,
    pub pages: u32,
    pub total: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum RoutePayload {
    Home,
    Doc {
        doc: Doc,
    },
    List {
        section: SectionRef,
        #[serde(flatten)]
        paging: Paging,
        #[serde(default)]
        items: Vec<Item>,
    },
    Content {
        #[serde(flatten)]
        paging: Paging,
        #[serde(default)]
        items: Vec<Item>,
        #[serde(default)]
        sections: Vec<Section>,
    },
    Feed {
        #[serde(flatten)]
        paging: Paging,
        #[serde(default)]
        posts: Vec<Post>,
    },
    Post {
        post: Post,
    },
    Tags {
        #[serde(default)]
        tags: Vec<TagCount>,
    },
    Tag {
        tag: String,
        #[serde(flatten)]
        paging: Paging,
        #[serde(default)]
        items: Vec<Item>,
    },
    Now(Box<Now>),
    Resume {
        #[serde(default)]
        title: String,
        #[serde(default)]
        sections: Vec<ResumeSection>,
    },
    Developers(Box<Developers>),
    Page {
        slug: String,
        #[serde(default)]
        title: String,
        #[serde(default)]
        markdown: String,
    },
    Redirect {
        to: String,
    },
    #[serde(other)]
    NotFound,
}

impl RoutePayload {
    pub fn name(&self) -> Option<&str> {
        Some(match self {
            RoutePayload::Doc { doc } => &doc.title,
            RoutePayload::Page { title, .. } => title,
            RoutePayload::List { section, .. } => &section.name,
            RoutePayload::Tag { tag, .. } => tag,
            RoutePayload::Tags { .. } => "Tags",
            RoutePayload::Feed { .. } | RoutePayload::Post { .. } => "Feed",
            RoutePayload::Content { .. } => "Content",
            RoutePayload::Now(_) => "Now",
            RoutePayload::Resume { .. } => "Resume",
            RoutePayload::Developers(_) => "Developers",
            RoutePayload::NotFound => "Not found",
            RoutePayload::Home | RoutePayload::Redirect { .. } => return None,
        })
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Now {
    pub title: String,
    pub bio: String,
    pub working: String,
    pub recent: Vec<Post>,
    pub find_me: Vec<Link>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ResumeSection {
    pub title: String,
    pub entries: Vec<ResumeEntry>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ResumeEntry {
    pub company: String,
    pub date: String,
    pub position: String,
    pub href: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Developers {
    pub title: String,
    pub lede: String,
    pub markdown_href: String,
    pub quickstart: String,
    pub endpoints: Vec<Endpoint>,
    pub sections: Vec<DevSection>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Endpoint {
    pub label: String,
    pub href: String,
    pub description: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct DevSection {
    pub title: String,
    pub body: String,
}

pub type Navigate = std::rc::Rc<dyn Fn(String, &mut gpui::Window, &mut gpui::App)>;

const BLOBS: &str = "https://blobs.farfield.systems/blobs/";
const WSRV: &str = "https://wsrv.nl/?";

pub fn img_url(cid: &str, width: u32, media: Option<&Media>) -> String {
    if !media.is_some_and(Media::is_raster) {
        return local_img_url(cid, width);
    }
    let query = form_urlencoded::Serializer::new(String::new())
        .append_pair("url", &format!("{BLOBS}{cid}"))
        .append_pair("w", &width.to_string())
        .append_pair("q", "80")
        .append_pair("output", "webp")
        .finish();
    format!("{WSRV}{query}")
}

fn local_img_url(cid: &str, width: u32) -> String {
    format!("{}/img/{cid}?w={width}", crate::route::origin())
}

pub fn local(url: &str) -> Option<String> {
    let query = url.strip_prefix(WSRV)?;
    let pairs: HashMap<String, String> = form_urlencoded::parse(query.as_bytes())
        .into_owned()
        .collect();
    let inner = pairs.get("url")?;
    if let Some(cid) = inner.strip_prefix(BLOBS) {
        let width = pairs.get("w")?.parse().ok()?;
        return Some(local_img_url(cid, width));
    }
    inner.starts_with("https://cdn.glass.photo/").then(|| {
        let src: String = form_urlencoded::byte_serialize(url.as_bytes()).collect();
        format!("{}/api/app/glass-image?src={src}", crate::route::origin())
    })
}

pub fn blob_url(cid: &str) -> String {
    format!("{}/img/{cid}", crate::route::origin())
}

#[cfg(test)]
mod tests {
    use super::{LinkKind, Links, Media, Paging, RoutePayload, img_url, local};

    fn media(mime: &str) -> Media {
        Media {
            mime: mime.into(),
            width: None,
            height: None,
            dominant_color: None,
            blurhash: None,
            thumb_cid: None,
        }
    }

    #[test]
    fn a_raster_comes_from_wsrv_with_the_worker_behind_it() {
        let url = img_url("bafkabc", 960, Some(&media("image/jpeg")));
        assert_eq!(
            url,
            "https://wsrv.nl/?url=https%3A%2F%2Fblobs.farfield.systems%2Fblobs%2Fbafkabc&w=960&q=80&output=webp"
        );
        assert_eq!(
            local(&url).as_deref(),
            Some("https://iammatthias.com/img/bafkabc?w=960")
        );
    }

    #[test]
    fn what_wsrv_would_spoil_or_can_t_judge_goes_through_the_worker() {
        for m in [Some(media("image/gif")), Some(media("image/svg+xml")), None] {
            assert_eq!(
                img_url("bafkabc", 480, m.as_ref()),
                "https://iammatthias.com/img/bafkabc?w=480"
            );
        }
        assert_eq!(local("https://iammatthias.com/img/bafkabc?w=480"), None);
    }

    #[test]
    fn the_glass_photograph_falls_back_to_its_proxy() {
        let pick =
            "https://wsrv.nl/?url=https%3A%2F%2Fcdn.glass.photo%2Fa%2Fb&w=960&q=80&output=webp";
        assert_eq!(
            local(pick).as_deref(),
            Some(
                "https://iammatthias.com/api/app/glass-image?src=https%3A%2F%2Fwsrv.nl%2F%3Furl%3Dhttps%253A%252F%252Fcdn.glass.photo%252Fa%252Fb%26w%3D960%26q%3D80%26output%3Dwebp"
            )
        );
        assert_eq!(
            local("https://wsrv.nl/?url=https%3A%2F%2Fexample.com%2Fa&w=960"),
            None
        );
    }

    #[test]
    fn listings_read_their_paging() {
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../worker/fixtures/app-api");
        let paging = |name: &str| {
            let bytes = std::fs::read(dir.join(format!("{name}.json"))).unwrap();
            match serde_json::from_slice::<RoutePayload>(&bytes).unwrap() {
                RoutePayload::List { paging, .. }
                | RoutePayload::Content { paging, .. }
                | RoutePayload::Feed { paging, .. }
                | RoutePayload::Tag { paging, .. } => paging,
                other => panic!("{name}: {other:?}"),
            }
        };
        let p = |page, pages, total| Paging { page, pages, total };
        assert_eq!(paging("list"), p(1, 5, 0));
        assert_eq!(paging("list-page-2"), p(2, 5, 0));
        assert_eq!(paging("content"), p(1, 9, 105));
        assert_eq!(paging("content-page-2"), p(2, 9, 105));
        assert_eq!(paging("feed"), p(1, 2, 24));
        assert_eq!(paging("feed-page-2"), p(2, 2, 24));
        assert_eq!(paging("tag"), p(1, 1, 1));
    }

    #[test]
    fn experiment_docs_read_their_links() {
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../worker/fixtures/app-api");
        let links = |name: &str| {
            let bytes = std::fs::read(dir.join(format!("{name}.json"))).unwrap();
            match serde_json::from_slice::<RoutePayload>(&bytes).unwrap() {
                RoutePayload::Doc { doc } => doc.links.unwrap(),
                other => panic!("{name}: {other:?}"),
            }
        };
        let rows = |l: &Links| {
            l.groups
                .iter()
                .map(|g| {
                    let kinds = g.links.iter().map(|l| (l.kind, l.destination.clone()));
                    (g.project.clone(), kinds.collect::<Vec<_>>())
                })
                .collect::<Vec<_>>()
        };
        let one = links("doc-links");
        let cta = one.cta.as_ref().unwrap();
        assert_eq!(
            (cta.kind, cta.text.as_str()),
            (LinkKind::Live, "Open buddydex.fun")
        );
        assert_eq!(
            rows(&one),
            vec![(
                None,
                vec![
                    (LinkKind::Live, "buddydex.fun".into()),
                    (LinkKind::Source, "GitHub".into()),
                    (LinkKind::Package, "npm".into()),
                ]
            )]
        );
        let many = links("doc-links-projects");
        assert!(many.cta.is_none());
        let projects: Vec<_> = rows(&many).into_iter().map(|(p, _)| p.unwrap()).collect();
        assert_eq!(projects, ["Sonde", "atproto-wc", "Nimbus"]);
    }
}
