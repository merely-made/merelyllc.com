use std::collections::BTreeMap;
use std::path::Path;

use crate::repositories::{AuthorityError, PublicSiteData, RepositoryRecord, ShowcaseRecord};
use crate::site::{
    ActivePage, PageMetadata, SiteView, element, hero_ledger, link, render_with, section_heading,
    shell, txt,
};

pub const METADATA: PageMetadata = PageMetadata {
    title: "Merely | Software that does what it says",
    description: "Merely makes a graph-shaped web browser and the apps around it: a practice toolkit for musicians, a plain-text editor, a simulated world, and community radio. Open source, local-first, from Ashland, Kentucky.",
    canonical_url: "https://merelyllc.com/",
};

pub fn document(root: &Path) -> Result<String, AuthorityError> {
    let data = PublicSiteData::load(root)?;
    Ok(document_for(&data))
}

pub fn document_for(data: &PublicSiteData) -> String {
    render_with(&METADATA, || view(data))
}

pub fn view(data: &PublicSiteData) -> SiteView {
    shell(
        ActivePage::Home,
        element(
            "main",
            &[("id", "main")],
            vec![
                hero(data),
                project_showcases(data),
                radio_feature(),
                principle(),
            ],
        ),
    )
}

fn hero(data: &PublicSiteData) -> SiteView {
    let authority = &data.authority;
    let public = authority
        .repositories
        .repository
        .iter()
        .filter(|r| r.public)
        .count();
    element(
        "section",
        &[
            ("class", "hero home-hero hero-split"),
            ("aria-labelledby", "home-title"),
        ],
        vec![
            element(
                "p",
                &[("class", "eyebrow")],
                vec![txt("Merely LLC · Ashland, Kentucky")],
            ),
            element(
                "h1",
                &[("id", "home-title")],
                vec![txt("Software that does what it says.")],
            ),
            element(
                "p",
                &[("class", "hero-copy")],
                vec![txt(
                    "I spent a decade wanting a different kind of web browser, so I'm building one, along with the apps that grew up around it. They keep your data on your own devices, they're open source, and they won't upsell you.",
                )],
            ),
            element(
                "div",
                &[("class", "hero-actions")],
                vec![
                    link("#apps", "See the apps", "button button-primary"),
                    link(
                        "/repos/",
                        "See how the pieces connect",
                        "button button-quiet",
                    ),
                ],
            ),
            hero_ledger(&[
                ("public repositories", public.to_string()),
                (
                    "relationships",
                    authority.relations.relation.len().to_string(),
                ),
                (
                    "apps shown here",
                    data.showcases.ordered().len().to_string(),
                ),
            ]),
            element(
                "div",
                &[("class", "signal-rule"), ("aria-hidden", "true")],
                vec![],
            ),
        ],
    )
}

fn radio_feature() -> SiteView {
    element(
        "section",
        &[("class", "content-section")],
        vec![
            section_heading("02", "community radio"),
            element(
                "article",
                &[("class", "feature-card")],
                vec![
                    element(
                        "div",
                        &[("class", "feature-copy")],
                        vec![
                            element(
                                "p",
                                &[("class", "card-kicker")],
                                vec![txt("Retinue · field status")],
                            ),
                            element(
                                "h3",
                                &[],
                                vec![txt("Radios that work when the towers do not.")],
                            ),
                            element(
                                "p",
                                &[],
                                vec![txt(
                                    "Small LoRa radios relay encrypted messages device to device without cell towers, internet service, or a monthly bill. Neighbors host them, and every radio added makes the network reach further. Three are passing messages on the workbench today; the next step is ten sites across five counties.",
                                )],
                            ),
                            element(
                                "div",
                                &[("class", "feature-links")],
                                vec![
                                    link("/radio.html", "How we can build it", "text-link"),
                                    link("/devices/", "Explore the hardware catalog", "text-link"),
                                ],
                            ),
                        ],
                    ),
                    element(
                        "dl",
                        &[("class", "status-list")],
                        vec![
                            status("radios on air", "3"),
                            status("mesh standards", "3"),
                            status("unit cost", "~ a tank of gas"),
                            status("monthly bill", "none"),
                        ],
                    ),
                ],
            ),
        ],
    )
}

fn status(term: &str, value: &str) -> SiteView {
    element(
        "div",
        &[("class", "status-row")],
        vec![
            element("dt", &[], vec![txt(term)]),
            element("dd", &[], vec![txt(value)]),
        ],
    )
}

fn project_showcases(data: &PublicSiteData) -> SiteView {
    let repositories = data
        .authority
        .repositories
        .repository
        .iter()
        .filter(|repository| repository.public)
        .map(|repository| (repository.id.as_str(), repository))
        .collect::<BTreeMap<_, _>>();
    let showcases = data
        .showcases
        .ordered()
        .into_iter()
        .map(|showcase| {
            let repository = repositories
                .get(showcase.repository.as_str())
                .expect("validated showcase repository");
            project_showcase(showcase, repository)
        })
        .collect();

    element(
        "section",
        &[
            ("class", "content-section home-showcase-section"),
            ("id", "apps"),
        ],
        vec![
            section_heading("01", "the apps"),
            element(
                "p",
                &[("class", "section-intro")],
                vec![txt(
                    "Every picture is a capture of the app itself, taken from its own repository. They show where the work is today, rough edges included.",
                )],
            ),
            element("div", &[("class", "home-showcase-list")], showcases),
            link(
                "/repos/",
                "Explore every repository and relationship",
                "button button-quiet showcase-index-link",
            ),
        ],
    )
}

fn project_showcase(showcase: &ShowcaseRecord, repository: &RepositoryRecord) -> SiteView {
    let image_src = format!("/{}", showcase.image);
    let profile_href = format!("/projects/{}/", repository.id);
    let (width, height) = showcase.image_size.unwrap_or((16, 9));
    let (width, height) = (width.to_string(), height.to_string());
    element(
        "article",
        &[("class", "home-showcase-card")],
        vec![
            element(
                "figure",
                &[("class", "home-showcase-figure")],
                vec![element(
                    "img",
                    &[
                        ("src", image_src.as_str()),
                        ("alt", showcase.alt.as_str()),
                        ("width", width.as_str()),
                        ("height", height.as_str()),
                        ("loading", "lazy"),
                        ("decoding", "async"),
                    ],
                    vec![],
                )],
            ),
            element(
                "div",
                &[("class", "home-showcase-copy")],
                vec![
                    element(
                        "p",
                        &[("class", "card-kicker")],
                        vec![txt(format!(
                            "{} · {} · {}",
                            repository.name,
                            repository.class.label(),
                            repository.status.label()
                        ))],
                    ),
                    element("h3", &[], vec![txt(&showcase.headline)]),
                    element("p", &[], vec![txt(&showcase.copy)]),
                    showcase_links(showcase, &profile_href),
                ],
            ),
        ],
    )
}

/// The profile link, and a link to the live app once one is published.
fn showcase_links(showcase: &ShowcaseRecord, profile_href: &str) -> SiteView {
    let mut links = Vec::new();
    if let Some(live_url) = &showcase.live_url {
        links.push(link(live_url, "Try it in your browser", "text-link"));
    }
    links.push(link(profile_href, "Read more", "text-link"));
    element("div", &[("class", "feature-links")], links)
}

fn principle() -> SiteView {
    element(
        "section",
        &[
            ("class", "closing-note"),
            ("aria-label", "Working principle"),
        ],
        vec![
            element("p", &[("class", "eyebrow")], vec![txt("working principle")]),
            element(
                "p",
                &[("class", "closing-copy")],
                vec![txt(
                    "Your tools should explain themselves, keep your data, and still work when somebody else's service is down.",
                )],
            ),
        ],
    )
}
