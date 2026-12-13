use std::collections::BTreeMap;
use std::path::Path;

use crate::repositories::{AuthorityError, PublicSiteData, RepositoryRecord, ShowcaseRecord};
use crate::site::{
    ActivePage, PageMetadata, SiteView, element, hero_ledger, link, render_with_body_end,
    section_heading, shell, txt,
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
    render_with_body_end(&METADATA, || view(data), CAROUSEL_SCRIPT)
}

/// Turns the stacked app cards into one carousel: a tab per app, arrows
/// (and the arrow keys) through every screenshot, and the card's text and
/// screenshot caption following along. Extra screenshots load only when
/// shown. Without script the cards stay stacked with their first image.
const CAROUSEL_SCRIPT: &str = "<script>(()=>{const l=document.querySelector('[data-showcase-carousel]');if(!l)return;const cards=[...l.querySelectorAll('.home-showcase-card')];if(cards.length<2)return;const slides=[];cards.forEach((c,ci)=>c.querySelectorAll('.home-showcase-figure img').forEach((im,ii)=>slides.push({c,ci,im,ii})));let i=0;const tabs=document.createElement('div');tabs.className='home-showcase-tabs';tabs.setAttribute('role','tablist');tabs.setAttribute('aria-label','Apps');const btns=cards.map((c,ci)=>{const b=document.createElement('button');b.type='button';b.className='home-showcase-tab';b.setAttribute('role','tab');b.textContent=c.dataset.appName;b.addEventListener('click',()=>go(slides.findIndex(s=>s.ci===ci)));tabs.append(b);return b});l.before(tabs);l.classList.add('is-carousel');cards.forEach(c=>{const f=c.querySelector('.home-showcase-figure');[['prev','Previous screenshot',-1,'\\u2039'],['next','Next screenshot',1,'\\u203a']].forEach(([k,a,d,t])=>{const b=document.createElement('button');b.type='button';b.className='home-showcase-step is-'+k;b.setAttribute('aria-label',a);b.textContent=t;b.addEventListener('click',()=>go(i+d));f.append(b)})});const key=e=>{if(e.key==='ArrowRight'){go(i+1);e.preventDefault()}if(e.key==='ArrowLeft'){go(i-1);e.preventDefault()}};tabs.addEventListener('keydown',key);l.addEventListener('keydown',key);function go(n){i=(n+slides.length)%slides.length;const s=slides[i];cards.forEach((c,ci)=>{c.hidden=ci!==s.ci});btns.forEach((b,ci)=>b.setAttribute('aria-selected',String(ci===s.ci)));const imgs=[...s.c.querySelectorAll('.home-showcase-figure img')];imgs.forEach((im,ii)=>{if(ii===s.ii){if(!im.getAttribute('src'))im.src=im.dataset.src;im.hidden=false}else im.hidden=true});const shot=s.c.querySelector('.home-showcase-shot');if(shot)shot.textContent=s.im.dataset.caption+(imgs.length>1?' ('+(s.ii+1)+' of '+imgs.length+')':'')}go(0)})()</script>";

pub fn view(data: &PublicSiteData) -> SiteView {
    shell(
        ActivePage::Home,
        element(
            "main",
            &[("id", "main")],
            vec![
                hero(data),
                principle(),
                project_showcases(data),
                radio_feature(),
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
                    "I spent a decade wanting a different kind of web browser, so I'm building it, along with a platform to empower people: keep your data on your own devices, talk to each other directly, and let a thousand communities bloom.",
                )],
            ),
            hero_ledger(&[
                ("public repositories", public.to_string()),
                (
                    "relationships",
                    authority.relations.relation.len().to_string(),
                ),
                (
                    "projects shown here",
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
                                vec![txt("Reticulum · community radio")],
                            ),
                            element("h3", &[], vec![txt("Radios that neighbors host.")]),
                            element(
                                "p",
                                &[],
                                vec![txt(
                                    "Small LoRa radios relay encrypted messages device to device, without cell towers, internet service or a monthly bill. Neighbors can host them, and every radio added makes the network reach further. They run on Reticulum (RNS), the established mesh stack its own open community has grown worldwide. We use and support it, alongside Retinue, our experimental Rust implementation, which we hope will one day bridge other mesh standards too.",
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
                    "Screenshots of the prototypes as they run today, rough edges included.",
                )],
            ),
            element(
                "div",
                &[
                    ("class", "home-showcase-list"),
                    ("data-showcase-carousel", ""),
                ],
                showcases,
            ),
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
    let mut figure = vec![element(
        "img",
        &[
            ("src", image_src.as_str()),
            ("alt", showcase.alt.as_str()),
            ("width", width.as_str()),
            ("height", height.as_str()),
            ("loading", "lazy"),
            ("decoding", "async"),
            ("data-caption", showcase.caption.as_str()),
        ],
        vec![],
    )];
    // Further screenshots wait, unloaded, for the carousel to show them.
    for extra in &showcase.images {
        let extra_src = format!("/{}", extra.image);
        figure.push(element(
            "img",
            &[
                ("class", "home-showcase-extra"),
                ("data-src", extra_src.as_str()),
                ("alt", extra.alt.as_str()),
                ("decoding", "async"),
                ("data-caption", extra.caption.as_str()),
                ("hidden", ""),
            ],
            vec![],
        ));
    }
    element(
        "article",
        &[
            ("class", "home-showcase-card"),
            ("data-app-name", repository.name.as_str()),
        ],
        vec![
            element("figure", &[("class", "home-showcase-figure")], figure),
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
                    element(
                        "p",
                        &[("class", "home-showcase-shot")],
                        vec![txt(&showcase.caption)],
                    ),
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
