// Copyright 2026 Mark Alan Boykin
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// SPDX-License-Identifier: MPL-2.0

//! /projects/turnstone/trail/: a real browsing trail, captured and exported by
//! Turnstone, drawn by the same pinned Graphshell viewer as /repos/.
//!
//! The site does not build Turnstone. It publishes, byte for byte, the host
//! dataset Turnstone's `browsing-host-dataset` wrote from the committed capture
//! delivery, and refuses one the viewer's own reader would refuse. How the
//! trail was recorded and exported is in the trail's `provenance.json`.

use std::collections::BTreeMap;
use std::path::Path;

use scenomise::host_dataset::{HostDatasetV1, parse_host_dataset};
use serde::Deserialize;

use crate::repositories::AuthorityError;
use crate::site::{
    ActivePage, PageMetadata, SiteView, element, external_link, hero_ledger, link,
    render_with_body_end, section_heading, shell, txt,
};

pub const METADATA: PageMetadata = PageMetadata {
    title: "A Turnstone browsing trail | Merely",
    description: "A real walk through the Merely repositories, captured by Turnstone and drawn by Graphshell: open a page, follow its links.",
    canonical_url: "https://merelyllc.com/projects/turnstone/trail/",
};
pub const PAGE_PATH: &str = "projects/turnstone/trail/index.html";
pub const DATASET_FILE: &str = "turnstone-trail-host-dataset.json";
pub const MOUNT_FILE: &str = "trail-mount.js";
pub const MOUNT_SCRIPT: &[u8] = include_bytes!("../../assets/trail-mount.js");
pub const TRAIL_DIR: &str = "content/trails/turnstone-merely-repos";
const SOURCE: &str =
    "https://github.com/merely-made/merelyllc.com/tree/main/content/trails/turnstone-merely-repos";

/// How the committed trail was made, as `provenance.json` records it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrailProvenance {
    pub recorded_on: String,
    pub browser: String,
    pub start: String,
    pub recorder: String,
    pub delivery: String,
    pub turnstone_commit: String,
    pub graphshell_commit: String,
    pub exporter: String,
    pub dataset: String,
    pub dataset_sha256: String,
}

pub struct TrailPage {
    pub html: String,
    pub dataset_json: String,
}

fn read(root: &Path, name: &str) -> Result<String, AuthorityError> {
    let path = root.join(TRAIL_DIR).join(name);
    std::fs::read_to_string(&path)
        .map_err(|error| AuthorityError::from_message(format!("read {}: {error}", path.display())))
}

/// Read the committed trail, check it as the viewer would, and build the page.
///
/// # Errors
///
/// A trail file is missing or malformed, the dataset's hash differs from its
/// provenance, or the viewer's reader refuses the dataset.
pub fn page(root: &Path) -> Result<TrailPage, AuthorityError> {
    let provenance: TrailProvenance = serde_json::from_str(&read(root, "provenance.json")?)
        .map_err(|error| AuthorityError::from_message(format!("trail provenance: {error}")))?;
    let dataset_json = read(root, &provenance.dataset)?;
    let digest = base16ct::lower::encode_string(&<sha2::Sha256 as sha2::Digest>::digest(
        dataset_json.as_bytes(),
    ));
    if digest != provenance.dataset_sha256 {
        return Err(AuthorityError::from_message(format!(
            "trail dataset hashes to {digest}, provenance records {}",
            provenance.dataset_sha256
        )));
    }
    let envelope = parse_host_dataset(&dataset_json)
        .map_err(|error| AuthorityError::from_message(format!("trail dataset: {error}")))?;
    let trail = Trail::of(&envelope);
    let bootstrap = format!("<script type=\"module\" src=\"/{MOUNT_FILE}\"></script>");
    let html = render_with_body_end(&METADATA, || view(&trail, &provenance), &bootstrap);
    Ok(TrailPage { html, dataset_json })
}

struct TrailPageRow {
    label: String,
    url: String,
    visits: u64,
    out: Vec<(String, String)>,
}

struct Trail {
    pages: Vec<TrailPageRow>,
    links: usize,
}

impl Trail {
    fn of(envelope: &HostDatasetV1) -> Self {
        let text = |row: &scenomise::projection::ProjectionOccurrence, field: &str| {
            row.values
                .get(field)
                .and_then(|value| value.text())
                .unwrap_or_default()
                .to_owned()
        };
        let mut pages: BTreeMap<String, TrailPageRow> = envelope
            .dataset
            .occurrences
            .iter()
            .map(|row| {
                let visits = match row.values.get("visits") {
                    Some(scenomise::projection::ProjectionValue::Number(n)) => *n as u64,
                    _ => 0,
                };
                (
                    row.occurrence_id.clone(),
                    TrailPageRow {
                        label: short_title(&text(row, "label")),
                        url: text(row, "page_url"),
                        visits,
                        out: Vec::new(),
                    },
                )
            })
            .collect();
        for relation in &envelope.relationships {
            let Some(to) = pages.get(&relation.to_occurrence) else {
                continue;
            };
            let target = (to.label.clone(), to.url.clone());
            if let Some(from) = pages.get_mut(&relation.from_occurrence) {
                from.out.push(target);
            }
        }
        let mut pages: Vec<_> = pages.into_values().collect();
        pages.sort_by(|a, b| b.out.len().cmp(&a.out.len()).then(a.url.cmp(&b.url)));
        Self {
            pages,
            links: envelope.relationships.len(),
        }
    }
}

/// GitHub titles repeat the site; keep the part a reader scans for.
fn short_title(title: &str) -> String {
    let title = title.strip_suffix(" · GitHub").unwrap_or(title);
    let title = title.strip_prefix("GitHub - ").unwrap_or(title);
    title.split(": ").next().unwrap_or(title).to_owned()
}

fn paragraph(text: impl Into<String>) -> SiteView {
    element("p", &[("class", "section-intro")], vec![txt(text)])
}

fn view(trail: &Trail, provenance: &TrailProvenance) -> SiteView {
    shell(
        ActivePage::Repositories,
        element(
            "main",
            &[("id", "main"), ("class", "roadmap-main")],
            vec![
                element(
                    "section",
                    &[
                        ("class", "hero roadmap-hero hero-split"),
                        ("aria-labelledby", "trail-title"),
                    ],
                    vec![
                        element("p", &[("class", "eyebrow")], vec![txt("turnstone · trail")]),
                        element(
                            "h1",
                            &[("id", "trail-title")],
                            vec![txt(
                                "A walk through the Merely repositories, as Turnstone keeps it.",
                            )],
                        ),
                        element(
                            "p",
                            &[("class", "hero-copy")],
                            vec![txt(format!(
                                "A browser started at {} and clicked through the links in each README. Turnstone's own capture turned those visits into a graph of pages and the links followed between them, and Graphshell draws it here. Recorded {}.",
                                provenance.start, provenance.recorded_on
                            ))],
                        ),
                        hero_ledger(&[
                            ("pages", trail.pages.len().to_string()),
                            ("links followed", trail.links.to_string()),
                        ]),
                    ],
                ),
                map_section(),
                pages_section(trail),
                provenance_section(provenance),
            ],
        ),
    )
}

fn map_section() -> SiteView {
    let runtime = crate::viewer::href("viewer.js");
    let style = crate::viewer::href("styles.css");
    let panel = super::repositories::graph_panel_href();
    let dataset = format!("/{DATASET_FILE}");
    element(
        "section",
        &[
            ("class", "content-section roadmap-map"),
            ("aria-labelledby", "trail-map-title"),
            ("data-trail-map", ""),
            ("data-viewer-runtime", &runtime),
            ("data-viewer-style", &style),
            ("data-viewer-panel", &panel),
            ("data-dataset-src", &dataset),
        ],
        vec![
            section_heading("01", "the graph"),
            element(
                "h3",
                &[("id", "trail-map-title")],
                vec![txt("Every page is a node; every link followed is an edge.")],
            ),
            paragraph(
                "Select a page to see where it led and where it was reached from, inspect a related page to follow the trail, or open the page itself.",
            ),
            element(
                "button",
                &[
                    ("type", "button"),
                    ("class", "graph-sandbox-open"),
                    ("data-trail-open", ""),
                ],
                vec![txt("Open the live graph")],
            ),
            element(
                "p",
                &[("data-trail-status", ""), ("role", "status")],
                vec![],
            ),
            element(
                "div",
                &[("data-trail-surface", ""), ("hidden", "hidden")],
                vec![],
            ),
        ],
    )
}

fn pages_section(trail: &Trail) -> SiteView {
    let rows = trail
        .pages
        .iter()
        .map(|page| {
            let mut children = vec![
                external_link(&page.url, page.label.clone(), "text-link"),
                txt(format!(
                    " · visited {} time{}",
                    page.visits,
                    if page.visits == 1 { "" } else { "s" }
                )),
            ];
            if !page.out.is_empty() {
                let mut targets = vec![txt(" · led to ")];
                for (index, (label, url)) in page.out.iter().enumerate() {
                    if index > 0 {
                        targets.push(txt(", "));
                    }
                    targets.push(external_link(url, label.clone(), "text-link"));
                }
                children.extend(targets);
            }
            element("li", &[], children)
        })
        .collect();
    element(
        "section",
        &[
            ("class", "content-section"),
            ("aria-labelledby", "trail-pages-title"),
        ],
        vec![
            section_heading("02", "the trail as text"),
            element(
                "h3",
                &[("id", "trail-pages-title")],
                vec![txt("The same graph, one page per line.")],
            ),
            element("ul", &[("class", "trail-pages")], rows),
        ],
    )
}

fn provenance_section(provenance: &TrailProvenance) -> SiteView {
    let turnstone = format!(
        "https://github.com/merely-made/turnstone/tree/{}",
        provenance.turnstone_commit
    );
    element(
        "section",
        &[
            ("class", "content-section"),
            ("aria-labelledby", "trail-source-title"),
        ],
        vec![
            section_heading("03", "how it was made"),
            element(
                "h3",
                &[("id", "trail-source-title")],
                vec![txt(
                    "Real visits, Turnstone's own code, the site's pinned viewer.",
                )],
            ),
            element(
                "ul",
                &[],
                vec![
                    element(
                        "li",
                        &[],
                        vec![txt(format!(
                            "Recorded by {} in {}.",
                            provenance.recorder, provenance.browser
                        ))],
                    ),
                    element(
                        "li",
                        &[],
                        vec![txt(format!(
                            "The browser's history became the capture delivery through {}.",
                            provenance.delivery
                        ))],
                    ),
                    element(
                        "li",
                        &[],
                        vec![
                            txt(format!(
                                "{} replayed it into a Mere host and exported the graph, at ",
                                provenance.exporter
                            )),
                            external_link(
                                &turnstone,
                                format!(
                                    "Turnstone {}",
                                    &provenance.turnstone_commit
                                        [..8.min(provenance.turnstone_commit.len())]
                                ),
                                "text-link",
                            ),
                            txt("."),
                        ],
                    ),
                    element(
                        "li",
                        &[],
                        vec![
                            txt("The viewer is the one "),
                            link("/repos/", "the repositories map", "text-link"),
                            txt(" uses, unchanged. "),
                            external_link(SOURCE, "The trail's files", "text-link"),
                            txt("."),
                        ],
                    ),
                ],
            ),
        ],
    )
}
