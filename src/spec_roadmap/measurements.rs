// Copyright 2026 Mark Alan Boykin
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// SPDX-License-Identifier: MPL-2.0

//! Counts and source links for the roadmap and feature chains.
use super::MeasuredRow;
use crate::spec_results::Fetched;
use crate::specs::{ClaimRecord, SpecRegistry};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

/// The site publishes GitHub links only to its catalogued merely-made
/// repositories (the artifact gate's rule); any other URL passes.
pub(super) fn publishable(url: &str, allowed: &BTreeSet<String>) -> bool {
    let Some(rest) = url.strip_prefix("https://github.com/") else {
        return true;
    };
    let mut parts = rest.split('/');
    let owner = parts.next().unwrap_or_default().to_ascii_lowercase();
    let repo = parts.next().map(str::to_ascii_lowercase);
    owner == "merely-made" && repo.is_none_or(|repo| allowed.contains(&format!("{owner}/{repo}")))
}

pub(super) fn count_text(claim: &ClaimRecord) -> Option<String> {
    let m = claim.measured.as_ref()?;
    let pair = |a: Option<u64>, b: Option<u64>, unit: &str| {
        a.zip(b)
            .filter(|(_, b)| *b > 0)
            .map(|(a, b)| format!("{a} / {b} {unit}"))
    };
    let vary = |counted: Option<String>, vary: Option<u64>| match vary {
        Some(n) if n > 0 => counted.map(|text| format!("{text}, {n} varying between runs")),
        _ => counted,
    };
    let scripted = vary(pair(m.wpt_pass, m.wpt_total, "passing"), m.wpt_vary).or_else(|| {
        vary(
            pair(m.files_all_pass, m.files, "files passing"),
            m.files_vary,
        )
    });
    let scripted = scripted.map(|mut text| {
        if let Some(counts) = claim.outcomes {
            for (n, label) in [
                (counts.failed, "failed"),
                (counts.unsupported, "unsupported"),
                (counts.outside_profile, "outside profile"),
                (counts.untested, "untested"),
            ] {
                if n != 0 {
                    let _ = write!(text, ", {n} {label}");
                }
            }
        }
        if !claim.related.is_empty() {
            text.insert_str(0, "RL rules: ");
            for (label, n, d) in &claim.related {
                let _ = write!(text, "\n{label}: {n} / {d}");
            }
            text.push_str("\nThese checks overlap. Some historical labels allow forms the grammar excludes, such as property chains in QL.");
        }
        text
    });
    let screenshots = pair(m.reftests_pass, m.reftests_run, "screenshot tests passing");
    let screenshots = vary(screenshots, m.reftests_vary);
    let tests: Vec<String> = scripted.into_iter().chain(screenshots).collect();
    (!tests.is_empty())
        .then(|| tests.join("; "))
        .or_else(|| pair(m.css_props_named, m.css_props_total, "CSS properties named"))
        .or_else(|| pair(m.idl_named, m.idl_total, "interfaces named"))
}

/// The line each `[[spec]]` id and each `[[claim]]` (by index) starts on.
pub(super) fn registry_lines(text: &str) -> (HashMap<String, usize>, Vec<usize>) {
    let mut specs = HashMap::new();
    let mut claims = Vec::new();
    for (number, line) in text.lines().enumerate() {
        if line == "[[claim]]" {
            claims.push(number + 1);
        } else if let Some(id) = line
            .strip_prefix("id = \"")
            .and_then(|r| r.strip_suffix('"'))
        {
            specs.insert(id.to_owned(), number + 1);
        }
    }
    (specs, claims)
}

pub(super) fn measured_rows(
    registry: &SpecRegistry,
    provenance: &BTreeMap<usize, Fetched>,
    names: &BTreeMap<&str, &str>,
    publish: impl Fn(String) -> Option<String>,
    claim_url: impl Fn(usize) -> String,
) -> Vec<MeasuredRow> {
    let mut measured = Vec::new();
    for (index, claim) in registry.claim.iter().enumerate() {
        let (Some(count), Some(m)) = (count_text(claim), claim.measured.as_ref()) else {
            continue;
        };
        let (source_label, source_url) = match provenance.get(&index) {
            Some(f) => (
                format!(
                    "{} at {}",
                    f.source.slug,
                    &f.commit[..f.commit.len().min(10)]
                ),
                publish(format!(
                    "https://github.com/{}/blob/{}/{}",
                    f.source.slug, f.commit, f.source.path
                )),
            ),
            None => (
                "copied into the registry".to_owned(),
                Some(claim_url(index)),
            ),
        };
        measured.push(MeasuredRow {
            spec_name: names
                .get(claim.spec.as_str())
                .copied()
                .unwrap_or(&claim.spec)
                .to_owned(),
            repo: claim.repo.clone(),
            count,
            on: m.on.clone(),
            source_label,
            source_url,
        });
    }

    measured
}
