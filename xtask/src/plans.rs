//! Validate the package graph described in plans/README.md.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Display};
use std::fs;
use std::path::Path;

const ROADMAP: &str = "plans/04-roadmap.md";
const INDEX_HEADING: &str = "## Package index";
const INTERFACE_SUFFIX: &str = " (interface)";
const MILESTONES: &[&str] = &[
    "M0", "M1", "M2", "M3a", "M3b", "M4", "M5a", "M5b", "M5c", "M5", "M6", "M7", "M8",
];

#[derive(Clone, Copy)]
struct Location<'a> {
    file: &'a str,
    line: usize,
}

impl Display for Location<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}:{}", self.file, self.line)
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Need {
    id: String,
    interface: bool,
}

struct Package<'a> {
    id: String,
    milestone: Option<&'a str>,
    needs: Vec<Need>,
    location: Location<'a>,
}

#[derive(Default)]
struct Report {
    errors: Vec<String>,
    interfaces: Vec<String>,
    packages: usize,
}

pub(crate) fn check(root: &Path) -> Result<(), String> {
    let read = |file: &Path| {
        fs::read_to_string(root.join(file)).map_err(|error| format!("{}: {error}", file.display()))
    };
    let directory = "plans/areas";
    let mut areas = Vec::new();
    let files = fs::read_dir(root.join(directory)).map_err(|e| format!("{directory}: {e}"))?;
    for entry in files {
        let entry = entry.map_err(|e| format!("{directory}: {e}"))?;
        let path = Path::new(directory).join(entry.file_name());
        if path.extension().is_some_and(|extension| extension == "md") {
            areas.push((path.to_string_lossy().replace('\\', "/"), read(&path)?));
        }
    }
    areas.sort_by(|left, right| left.0.cmp(&right.0));
    let roadmap = read(Path::new(ROADMAP))?;
    let report = validate(
        areas
            .iter()
            .map(|(file, text)| (file.as_str(), text.as_str())),
        &roadmap,
    );
    for interface in report.interfaces {
        println!("{interface}");
    }
    if !report.errors.is_empty() {
        return Err(report.errors.join("\n"));
    }
    println!("{} plan packages checked.", report.packages);
    Ok(())
}

fn validate<'a>(areas: impl IntoIterator<Item = (&'a str, &'a str)>, roadmap: &str) -> Report {
    let mut report = Report::default();
    let mut rows = BTreeMap::<String, Vec<Package<'_>>>::new();
    let mut area_files = BTreeSet::new();
    for (file, text) in areas {
        if let Some(area) = file_area(file) {
            area_files.insert(area);
        }
        for package in area_packages(file, text, &mut report.errors) {
            rows.entry(package.id.clone()).or_default().push(package);
        }
    }
    let index = roadmap_packages(roadmap, &mut report.errors);
    let mut packages = BTreeMap::new();
    for (id, mut definitions) in rows {
        let mut owners = definitions.iter().enumerate().filter(|(_, row)| {
            file_area(row.location.file).is_some_and(|area| id.starts_with(area))
        });
        let definition = if let Some((position, owner)) = owners.next() {
            for (_, duplicate) in owners {
                report.errors.push(format!(
                    "{}: duplicate definition of {id} (first at {})",
                    duplicate.location, owner.location
                ));
            }
            position
        } else if let Some((area, _)) = id.split_once('/')
            && area_files.contains(area)
        {
            for row in definitions {
                report.errors.push(format!(
                    "{}: {id} has no definition in area {area}",
                    row.location
                ));
            }
            continue;
        } else if definitions.len() == 1 {
            // For example, area 18 defines 02/B1, which has no area file.
            0
        } else {
            for row in definitions {
                report.errors.push(format!(
                    "{}: {id} has multiple definitions outside its own area",
                    row.location
                ));
            }
            continue;
        };
        let package = definitions.swap_remove(definition);
        let needs: BTreeSet<_> = package.needs.iter().collect();
        for mirror in &definitions {
            if mirror.needs.iter().collect::<BTreeSet<_>>() != needs {
                report.errors.push(format!(
                    "{}: {id} repeats different needs than its definition at {}",
                    mirror.location, package.location
                ));
                for need in &mirror.needs {
                    if !index.contains_key(need.id.as_str()) && !needs.contains(need) {
                        report.errors.push(format!(
                            "{}: {id} mirror names {} outside the roadmap",
                            mirror.location, need.id
                        ));
                    }
                }
            }
        }
        if let Some(&(milestone, location)) = index.get(id.as_str()) {
            for row in std::iter::once(&package).chain(&definitions) {
                if let Some(table_milestone) = row.milestone
                    && table_milestone != milestone
                {
                    report.errors.push(format!(
                        "{}: {id} is in {table_milestone} here and {milestone} in the roadmap at {location}",
                        row.location
                    ));
                }
            }
        } else {
            report.errors.push(format!(
                "{}: {id} has no milestone in the roadmap ({ROADMAP})",
                package.location
            ));
        }
        packages.insert(id, package);
    }
    if packages.is_empty() {
        report
            .errors
            .push("plans/areas: no package rows found".into());
    }
    for (id, (_, location)) in index {
        if !packages.contains_key(&id) {
            report
                .errors
                .push(format!("{location}: roadmap names undefined package {id}"));
        }
    }

    for package in packages.values() {
        for need in &package.needs {
            check_need(package, need, &packages, &mut report);
        }
    }
    let mut visited = BTreeSet::new();
    let mut path = Vec::new();
    for id in packages.keys() {
        visit(id, &packages, &mut visited, &mut path, &mut report.errors);
    }
    report.packages = packages.len();
    report
}

fn file_area(file: &str) -> Option<&str> {
    let name = file.rsplit('/').next()?;
    let (area, _) = name.split_once('-')?;
    is_area(area).then_some(area)
}

fn is_area(area: &str) -> bool {
    area.len() == 2 && area.bytes().all(|byte| byte.is_ascii_digit())
}

fn uncode(text: &str) -> &str {
    text.strip_prefix('`')
        .and_then(|text| text.strip_suffix('`'))
        .unwrap_or(text)
}

fn package_id(token: &str, local_area: Option<&str>) -> Option<String> {
    let token = uncode(token.trim());
    let (area, name) = match token.split_once('/') {
        Some(parts) => parts,
        None => (local_area?, token),
    };
    let prefix_len = name.bytes().take_while(u8::is_ascii_uppercase).count();
    let (prefix, rest) = name.split_at(prefix_len);
    let rest = if let Some(after_dash) = rest.strip_prefix('-') {
        let suffix_len = after_dash
            .bytes()
            .take_while(u8::is_ascii_lowercase)
            .count();
        if suffix_len == 0 {
            return None;
        }
        &after_dash[suffix_len..]
    } else {
        rest
    };
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    if is_area(area)
        && !prefix.is_empty()
        && digits > 0
        && rest[digits..].bytes().all(|byte| byte.is_ascii_lowercase())
    {
        Some(format!("{area}/{name}"))
    } else {
        None
    }
}

// A pipe escaped in Markdown, or inside a single-backtick code span, is cell text.
fn cells(line: &str) -> Option<Vec<&str>> {
    let line = line.trim().strip_prefix('|')?.strip_suffix('|')?;
    let mut cells = Vec::new();
    let (mut start, mut escaped, mut code) = (0, false, false);
    for (index, byte) in line.bytes().enumerate() {
        match byte {
            _ if escaped => escaped = false,
            b'\\' => escaped = true,
            b'`' => code = !code,
            b'|' if !code => {
                cells.push(line[start..index].trim());
                start = index + 1;
            }
            _ => {}
        }
    }
    if escaped || code {
        return None;
    }
    cells.push(line[start..].trim());
    Some(cells)
}

fn area_packages<'a>(file: &'a str, text: &'a str, errors: &mut Vec<String>) -> Vec<Package<'a>> {
    let mut packages = Vec::new();
    let mut in_section = false;
    let mut in_table = false;
    for (line, text) in text.lines().enumerate() {
        if text.starts_with("## ") {
            in_section = text == "## Work packages";
        }
        let heading = text.starts_with('#') && text.trim_start_matches('#').starts_with(' ');
        if !in_section || text.trim().is_empty() || heading {
            in_table = false;
            continue;
        }
        let location = Location {
            file,
            line: line + 1,
        };
        // Some sections also contain unrelated tables. Recognise a package
        // header even when a missing outer pipe prevents normal cell parsing.
        let mut labels = text
            .trim()
            .trim_start_matches('|')
            .split('|')
            .map(str::trim);
        let header = labels.next() == Some("ID")
            || (labels.nth(1) == Some("Crates") && labels.next() == Some("Needs"));
        if !in_table && !header {
            continue;
        }
        // Only a blank line or heading ends a table. Keep checking later
        // packages even if this line was wrapped, truncated or annotated.
        in_table = true;
        let Some(cells) = cells(text) else {
            errors.push(format!(
                "{location}: invalid package table line: expected one line with outer pipes and closed code spans"
            ));
            continue;
        };
        if header {
            if !matches!(cells.as_slice(), ["ID", _, "Crates", "Needs", _])
                || cells.iter().any(|cell| cell.is_empty())
            {
                errors.push(format!(
                    "{location}: invalid package header: expected five columns with ID first, Crates third and Needs fourth"
                ));
            }
            continue;
        }
        if cells.len() == 5
            && cells.iter().all(|cell| {
                let rule = cell.trim_matches(':');
                !rule.is_empty() && rule.bytes().all(|b| b == b'-')
            })
        {
            continue;
        }
        if cells.iter().any(|cell| cell.is_empty()) {
            errors.push(format!("{location}: empty package cell"));
            continue;
        }
        if let [id_cell, _, _, needs_cell, _] = cells.as_slice() {
            let (ids, milestone) = id_cell
                .split_once(" (")
                .map_or((*id_cell, None), |(ids, suffix)| {
                    (ids, suffix.strip_suffix(')'))
                });
            let needs = parse_needs(needs_cell, ids, location, errors);
            for token in ids.split(',') {
                let Some(id) = package_id(token, file_area(file)) else {
                    errors.push(format!("{location}: invalid package id {token:?}"));
                    continue;
                };
                let milestone = milestone.filter(|entry| MILESTONES.contains(entry));
                if milestone.is_none() {
                    errors.push(format!(
                        "{location}: {id} has no valid milestone in its package row ({id_cell})"
                    ));
                }
                packages.push(Package {
                    id,
                    milestone,
                    needs: needs.clone(),
                    location,
                });
            }
        } else {
            errors.push(format!(
                "{location}: invalid package row: expected five cells"
            ));
        }
    }
    packages
}

fn parse_needs(
    cell: &str,
    ids: &str,
    location: Location<'_>,
    errors: &mut Vec<String>,
) -> Vec<Need> {
    if cell == "—" {
        return Vec::new();
    }
    cell.split(',')
        .filter_map(|token| {
            let token = token.trim();
            let (id, interface) = token
                .strip_suffix(INTERFACE_SUFFIX)
                .map_or((token, false), |id| (id, true));
            if let Some(id) = package_id(id, file_area(location.file)) {
                Some(Need { id, interface })
            } else {
                errors.push(format!(
                    "{location}: {ids} has invalid need {token:?}; use a package id"
                ));
                None
            }
        })
        .collect()
}

fn roadmap_packages<'a>(
    text: &'a str,
    errors: &mut Vec<String>,
) -> BTreeMap<String, (&'a str, Location<'static>)> {
    let mut packages = BTreeMap::new();
    let mut in_index = false;
    let mut found_index = false;
    let mut milestone = None;
    for (line, text) in text.lines().enumerate() {
        let location = Location {
            file: ROADMAP,
            line: line + 1,
        };
        if text.starts_with("## ") {
            in_index = text == INDEX_HEADING;
            if in_index && found_index {
                errors.push(format!("{location}: duplicate {INDEX_HEADING}"));
            }
            found_index |= in_index;
            milestone = None;
            continue;
        }
        if !in_index || text.trim().is_empty() {
            continue;
        }
        if let Some(heading) = text.strip_prefix("### ") {
            milestone = Some(heading).filter(|entry| MILESTONES.contains(entry));
            if milestone.is_none() {
                errors.push(format!("{location}: invalid roadmap milestone {heading:?}"));
            }
        } else if let Some(list) = text.strip_prefix("- ") {
            for token in list.split(',') {
                let Some(id) = package_id(token, None) else {
                    errors.push(format!("{location}: invalid roadmap package id {token:?}"));
                    continue;
                };
                let Some(milestone) = milestone else {
                    errors.push(format!(
                        "{location}: {id} is listed without a roadmap milestone"
                    ));
                    continue;
                };
                if let Some((previous, first)) = packages.insert(id.clone(), (milestone, location))
                {
                    errors.push(format!(
                        "{location}: {id} is listed twice in the roadmap ({previous} at {first}, {milestone} here)"
                    ));
                }
            }
        } else if milestone.is_some() || !text.starts_with(char::is_alphabetic) {
            // The index may introduce the list with prose before its first milestone.
            errors.push(format!(
                "{location}: expected a roadmap milestone heading or an unindented '- ' package list"
            ));
        }
    }
    if !found_index {
        errors.push(format!("{ROADMAP}:1: missing {INDEX_HEADING}"));
    }
    packages
}

fn check_need(
    package: &Package<'_>,
    need: &Need,
    packages: &BTreeMap<String, Package<'_>>,
    report: &mut Report,
) {
    let Package { id, location, .. } = package;
    let Some(target) = packages.get(&need.id) else {
        report.errors.push(format!(
            "{location}: {id} needs undefined package {}",
            need.id
        ));
        return;
    };
    let (Some(source), Some(destination)) = (package.milestone, target.milestone) else {
        return;
    };
    let order = |milestone| MILESTONES.iter().position(|entry| *entry == milestone);
    if need.interface && order(source) < order(destination) {
        report.interfaces.push(format!(
            "{location}: {id} ({source}) builds against the interface of {} ({destination}, {})",
            target.id, target.location
        ));
    } else if need.interface {
        report.errors.push(format!(
            "{location}: {id} ({source}) marks {} ({destination}, {}) as an interface; the marker requires a later scheduled package",
            target.id, target.location
        ));
    } else if order(source) < order(destination) {
        report.errors.push(format!(
            "{location}: {id} ({source}) needs later package {} ({destination}, {})",
            target.id, target.location
        ));
    }
}

fn visit<'a>(
    id: &'a str,
    packages: &'a BTreeMap<String, Package<'a>>,
    visited: &mut BTreeSet<&'a str>,
    path: &mut Vec<&'a str>,
    errors: &mut Vec<String>,
) {
    if let Some(start) = path.iter().position(|entry| *entry == id) {
        let cycle = path[start..].iter().copied().chain([id]);
        let trace: Vec<_> = cycle
            .map(|id| format!("{id} ({})", packages[id].location))
            .collect();
        errors.push(format!(
            "{}: dependency cycle: {}",
            packages[id].location,
            trace.join(" -> ")
        ));
    } else if visited.insert(id) {
        path.push(id);
        for need in &packages[id].needs {
            if packages.contains_key(&need.id) {
                visit(&need.id, packages, visited, path, errors);
            }
        }
        path.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: &str = "plans/areas/10-test.md";
    const HEADER: &str = concat!(
        "## Work packages\n",
        "| ID | Package | Crates | Needs | Done when |\n",
        "|---|---|---|---|---|\n",
    );

    fn fixture(rows: &str, entries: &str) -> Report {
        validate(
            [(AREA, format!("{HEADER}{rows}").as_str())],
            &format!("{INDEX_HEADING}\n{entries}"),
        )
    }

    #[test]
    fn clean_plans_allow_local_and_cross_area_needs_and_mirrors() {
        let first = format!("{HEADER}| P1 (M0) | one | proto | — | fixture `a\\|b` |\n");
        let second = format!(
            "{HEADER}| 10/P1 (M0) | mirror | proto | — | fixture |\n\
             | S1, S2 (M1) | two rows with shared prose | store | `10/P1` | fixture |\n\
             | S3 (M1) | local dependency | store | S2 | fixture |"
        );
        let report = validate(
            [
                (AREA, first.as_str()),
                ("plans/areas/11-test.md", second.as_str()),
            ],
            "## Package index\n### M0\n- `10/P1`\n### M1\n- `11/S1`, `11/S2`, `11/S3`",
        );
        assert_eq!(report.errors, Vec::<String>::new());
        assert_eq!(report.packages, 4);
    }

    #[test]
    fn undefined_need_names_its_source_and_target() {
        let report = fixture(
            "| P1 (M0) | one | proto | 11/S4 | fixture |",
            "### M0\n- `10/P1`",
        );
        assert_eq!(
            report.errors,
            [format!("{AREA}:4: 10/P1 needs undefined package 11/S4")]
        );
    }

    #[test]
    fn cycle_lists_the_closed_path_and_every_row_location() {
        let report = fixture(
            "| P1 (M1) | one | proto | P2 (interface) | fixture |\n\
             | P2 (M2) | two | proto | P3 | fixture |\n\
             | P3 (M2) | three | proto | P1 | fixture |",
            "### M1\n- `10/P1`\n### M2\n- `10/P2`, `10/P3`",
        );
        assert_eq!(
            report.errors,
            [format!(
                "{AREA}:4: dependency cycle: 10/P1 ({AREA}:4) -> 10/P2 ({AREA}:5) -> 10/P3 ({AREA}:6) -> 10/P1 ({AREA}:4)"
            )]
        );
    }

    #[test]
    fn inversion_between_m3a_and_m3b_names_both_packages_and_milestones() {
        let report = fixture(
            "| P1 (M3a) | one | proto | P2 | fixture |\n| P2 (M3b) | two | proto | — | fixture |",
            "### M3a\n- `10/P1`\n### M3b\n- `10/P2`",
        );
        assert_eq!(
            report.errors,
            [format!(
                "{AREA}:4: 10/P1 (M3a) needs later package 10/P2 (M3b, {AREA}:5)"
            )]
        );
    }

    #[test]
    fn missing_milestone_in_area_row_names_the_row() {
        let report = fixture("| P1 | one | proto | — | fixture |", "### M0\n- `10/P1`");
        assert_eq!(
            report.errors,
            [format!(
                "{AREA}:4: 10/P1 has no valid milestone in its package row (P1)"
            )]
        );
    }

    #[test]
    fn missing_index_entry_names_the_area_row_and_roadmap() {
        let report = fixture("| P1 (M0) | one | proto | — | fixture |", "### M0");
        assert_eq!(
            report.errors,
            [format!(
                "{AREA}:4: 10/P1 has no milestone in the roadmap ({ROADMAP})"
            )]
        );
    }

    #[test]
    fn milestone_mismatch_names_both_locations() {
        let report = fixture(
            "| P1 (M1) | one | proto | — | fixture |",
            "### M0\n- `10/P1`",
        );
        assert_eq!(
            report.errors,
            [format!(
                "{AREA}:4: 10/P1 is in M1 here and M0 in the roadmap at {ROADMAP}:3"
            )]
        );
    }

    #[test]
    fn an_interface_of_a_later_package_is_listed() {
        let report = fixture(
            "| P1 (M1) | one | proto | `P2` (interface) | fixture |\n\
             | P2 (M2) | two | proto | — | fixture |",
            "### M1\n- `10/P1`\n### M2\n- `10/P2`",
        );
        assert!(report.errors.is_empty());
        assert_eq!(
            report.interfaces,
            [format!(
                "{AREA}:4: 10/P1 (M1) builds against the interface of 10/P2 (M2, {AREA}:5)"
            )]
        );
    }

    #[test]
    fn free_text_cannot_mark_an_interface() {
        let report = fixture(
            "| P1 (M1) | one | proto | P2 as an interface | fixture |\n\
             | P2 (M2) | two | proto | — | fixture |",
            "### M1\n- `10/P1`\n### M2\n- `10/P2`",
        );
        assert_eq!(
            report.errors,
            [format!(
                "{AREA}:4: P1 has invalid need \"P2 as an interface\"; use a package id"
            )]
        );
    }

    #[test]
    fn invalid_package_headers_do_not_hide_a_second_table() {
        for header in [
            "| ID | Milestone | Package | Crates | Needs | Done when |",
            "| ID | Package | Needs | Done when |",
            "| ID | Package | Crates | Depends | Done when |",
            "| Name | Package | Crates | Needs | Done when |",
            "| ID | Package | Crates | Needs | Done when",
            "|Name|Package|Crates|Needs|Done when|",
            "|ID||Crates|Needs|Done when|",
            "ID | Package | Crates | Needs | Done when |",
        ] {
            let report = fixture(
                &format!(
                    "| P1 (M0) | ok | proto | — | ok |\n\n{header}\n|---|---|---|---|---|\n| P2 (M1) | bad | proto | 99/X1 | bad |"
                ),
                "### M0\n- 10/P1",
            );
            assert!(
                report
                    .errors
                    .iter()
                    .any(|e| e.starts_with(&format!("{AREA}:6:"))),
                "{header}: {:?}",
                report.errors
            );
        }
    }

    #[test]
    fn non_package_tables_and_introductory_text_are_allowed() {
        let text = format!(
            "## Work packages\n| Slice | Goal |\n|---|---|\n| A | description |\n\n\
             | ID | What | Crates | Needs | Done when |\n|---|---|---|---|---|\n\
             | P1 (M0) | description | proto | — | done |\n\n\
             {HEADER}| P2 (M1) | second | proto | P1 | done |\n## Tests\nother text"
        );
        let report = validate(
            [(AREA, text.as_str())],
            "## Package index\n\nOne entry per package.\n\n### M0\n- 10/P1\n### M1\n- `10/P2`",
        );
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        assert_eq!(report.packages, 2);
    }

    #[test]
    fn malformed_rows_report_the_line_and_keep_checking_the_table() {
        for bad in [
            "| P2 (M0) | bad | proto | — | missing pipe",
            "P2 (M0) | bad | proto | — | missing pipe |",
            "| P2 (M0) | bad | proto | — | bad | <!-- note -->",
            "wrapped continuation",
            "| P2 (M0) | bad | proto | — | escaped \\|",
            "| P2 (M0) | bad | proto | — | `unclosed |",
            "| P2 (M0) | bad | proto | — | |",
        ] {
            let report = fixture(
                &format!(
                    "| P1 (M0) | ok | proto | — | ok |\n{bad}\n| P3 (M0) | bad | proto | 11/S9 | bad |"
                ),
                "### M0\n- 10/P1, 10/P3",
            );
            assert!(
                report
                    .errors
                    .iter()
                    .any(|e| e.starts_with(&format!("{AREA}:5:"))),
                "{bad}: {:?}",
                report.errors
            );
            assert!(
                report
                    .errors
                    .contains(&format!("{AREA}:6: 10/P3 needs undefined package 11/S9"))
            );
        }
    }

    #[test]
    fn a_mirror_cannot_replace_a_missing_owner_in_an_existing_area() {
        let other = "plans/areas/11-test.md";
        let mirror = format!("{HEADER}| 10/P1 (M0) | mirror | proto | — | ok |");
        let index = "## Package index\n### M0\n- 10/P1";
        let report = validate([(other, mirror.as_str()), (AREA, HEADER)], index);
        assert!(
            report
                .errors
                .contains(&format!("{other}:4: 10/P1 has no definition in area 10"))
        );
        assert_eq!(report.packages, 0);
        assert!(
            validate([(other, mirror.as_str())], index)
                .errors
                .is_empty()
        );
    }

    #[test]
    fn roadmap_rejects_unexpected_lines_and_still_finds_the_next_duplicate() {
        for line in [
            "  `10/P1`",
            "  - 10/P1",
            "* `10/P1`",
            "extra prose",
            "#### M2",
        ] {
            let report = fixture(
                "| P1 (M0) | one | proto | — | ok |",
                &format!("### M0\n- 10/P1\n{line}\n- `10/P1`"),
            );
            assert!(
                report
                    .errors
                    .iter()
                    .any(|e| e.starts_with(&format!("{ROADMAP}:4:"))),
                "{line}: {:?}",
                report.errors
            );
            assert!(
                report
                    .errors
                    .iter()
                    .any(|e| e.starts_with(&format!("{ROADMAP}:5: 10/P1 is listed twice")))
            );
        }
    }

    #[test]
    fn roadmap_ids_allow_only_one_pair_of_backticks_and_no_inner_spaces() {
        for token in ["``10/P1``", "` 10/P1 `", "10/P1`", "`10/P1"] {
            let report = fixture(
                "| P1 (M0) | one | proto | — | ok |",
                &format!("### M0\n- 10/P1, {token}"),
            );
            assert!(
                report
                    .errors
                    .iter()
                    .any(|e| e.starts_with(&format!("{ROADMAP}:3: invalid roadmap package id"))),
                "{token}: {:?}",
                report.errors
            );
        }
    }
}
