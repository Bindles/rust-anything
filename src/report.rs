//! Renders a [`Report`] as a Markdown migration plan for people.

use std::fmt::Write;

use crate::analyze::{Report, Status, UnitReport};

const DETAILED_CANDIDATES: usize = 5;

pub fn markdown(report: &Report, title: &str) -> String {
    let mut out = String::new();
    // Writing to a String cannot fail.
    let _ = render(&mut out, report, title);
    if let Some(w) = &report.whole_app {
        let _ = whole_app(&mut out, w);
    }
    out
}

fn whole_app(out: &mut String, w: &crate::whole_app::WholeApp) -> std::fmt::Result {
    writeln!(out, "\n## Whole app\n")?;
    writeln!(out, "Shape: **{}**.\n", w.shape)?;
    writeln!(out, "| Entry point | Kind | Found from |")?;
    writeln!(out, "| --- | --- | --- |")?;
    for e in &w.entry_points {
        let name = e.name.as_ref().map_or(String::new(), |n| format!("{n}: "));
        writeln!(out, "| {name}`{}` | {} | {} |", e.path, e.kind, e.evidence)?;
    }
    writeln!(out, "\n### Every dependency\n")?;
    if w.dependencies.is_empty() {
        writeln!(out, "None.")?;
    } else {
        writeln!(
            out,
            "| Dependency | Declared | Used by | Rust | Fit | Note |"
        )?;
        writeln!(out, "| --- | --- | --- | --- | --- | --- |")?;
        for d in &w.dependencies {
            let others: Vec<String> = d
                .names
                .iter()
                .filter(|n| **n != d.name)
                .map(|n| format!("`{n}`"))
                .collect();
            writeln!(
                out,
                "| `{}`{} | {} | {} | {} | {} | {} |",
                d.name,
                if others.is_empty() {
                    String::new()
                } else {
                    format!(" (also {})", others.join(", "))
                },
                if d.declared { "yes" } else { "no" },
                d.used_by,
                d.crates.unwrap_or("?"),
                d.fit,
                d.note
            )?;
        }
    }
    writeln!(out, "\n### Pieces, in port order\n")?;
    for p in &w.pieces {
        writeln!(
            out,
            "- wave {}: {}{} ({})",
            p.wave,
            p.units
                .iter()
                .map(|u| format!("`{u}`"))
                .collect::<Vec<_>>()
                .join(", "),
            if p.tangled {
                ", tangled: one piece"
            } else {
                ""
            },
            count(p.loc, "line")
        )?;
    }
    writeln!(out, "\n### Decisions for the user\n")?;
    for d in &w.decisions {
        writeln!(
            out,
            "**{}** ({}): {}\n\n> {}\n",
            d.id, d.topic, d.question, d.recommendation
        )?;
    }
    Ok(())
}

fn render(out: &mut String, r: &Report, title: &str) -> std::fmt::Result {
    let s = &r.summary;
    let names_language = r.no_source_warning().is_none();
    if names_language {
        writeln!(
            out,
            "# Rust migration plan: {title} ({})\n",
            r.language.name()
        )?;
    } else {
        writeln!(out, "# Rust migration plan: {title}\n")?;
    }
    writeln!(
        out,
        "{}, {} ({}), {}, {}, grouped into {}.\n",
        count(s.packages, "package"),
        count(s.source_files, "source file"),
        count(s.loc, "line"),
        count(s.test_files, "test file"),
        count(s.ui_files, "UI file"),
        count(s.units, "unit")
    )?;
    for warning in &r.warnings {
        writeln!(out, "> **Warning:** {warning}\n")?;
    }
    writeln!(
        out,
        "| Ready | Caution | Blocked | Keep in source language |"
    )?;
    writeln!(out, "| ---: | ---: | ---: | ---: |")?;
    writeln!(
        out,
        "| {} | {} | {} | {} |\n",
        s.ready, s.caution, s.blocked, s.keep
    )?;
    // `analyze` decides keep and blocked before a parse error, and a test file belongs to no
    // unit: saying every unit with a parse error is caution contradicts the table above it
    // (0 caution, 1 keep), so the note says what holds for any unit that has one.
    if s.parse_errors > 0 {
        writeln!(
            out,
            "> {} had parse errors: units that hold one have partial results, and are marked \
             caution unless they were already blocked or kept.\n",
            count(s.parse_errors, "file")
        )?;
    }

    writeln!(out, "## Start here\n")?;
    if r.start_here.is_empty() {
        if s.blocked > 0 {
            writeln!(
                out,
                "No unit is a safe first port yet. See the blocked units and dependencies below.\n"
            )?;
        } else if s.units == 0 {
            writeln!(out, "No unit to port was found.\n")?;
        } else if s.ready + s.caution == 0 {
            writeln!(
                out,
                "No unit to port first: every unit stays in the source language.\n"
            )?;
        } else if r
            .units
            .iter()
            .any(|u| u.status == Status::Caution && u.exports > 0 && u.bridgeable == 0)
        {
            // The units export functions, but `bridge` keeps each one (#1402): say why here, as
            // the per-unit details are only rendered for `start_here`.
            writeln!(
                out,
                "No unit can be bridged as it is: these units export functions that stay in the source language.\n"
            )?;
            for u in r
                .units
                .iter()
                .filter(|u| u.status == Status::Caution && u.exports > 0 && u.bridgeable == 0)
            {
                match u.notes.first() {
                    Some(note) => writeln!(out, "- `{}`: {note}", u.id)?,
                    None => writeln!(out, "- `{}`", u.id)?,
                }
            }
            writeln!(out)?;
        } else {
            writeln!(
                out,
                "No unit exports anything a bridge can carry yet: the units below expose constants, types or nothing a port could call.\n"
            )?;
        }
    } else {
        writeln!(
            out,
            "Best first ports: safe to port (readiness) and worth porting (loops and string work, tests, size).\n"
        )?;
        writeln!(
            out,
            "| # | Unit | Lines | Priority | Readiness | Tests | Bridge | Main risks |"
        )?;
        writeln!(
            out,
            "| ---: | --- | ---: | ---: | ---: | ---: | --- | --- |"
        )?;
        for (i, id) in r.start_here.iter().enumerate() {
            let Some(u) = unit(r, id) else { continue };
            writeln!(
                out,
                "| {} | `{}` | {} | {} | {} | {} | {} | {} |",
                i + 1,
                u.id,
                u.loc,
                u.priority,
                u.readiness,
                u.direct_tests,
                u.bridge.label(),
                top_risks(u, 3)
            )?;
        }
        writeln!(out)?;
        for id in r.start_here.iter().take(DETAILED_CANDIDATES) {
            if let Some(u) = unit(r, id) {
                unit_detail(out, u)?;
            }
        }
    }

    if !r.units.is_empty() {
        writeln!(out, "## Order by package\n")?;
        writeln!(
            out,
            "Packages come after the workspace packages they use. Inside a package, port by wave: a unit's imports are in earlier waves.\n"
        )?;
        for p in &r.packages {
            let deps = if p.workspace_deps.is_empty() {
                String::new()
            } else {
                format!(", uses {}", p.workspace_deps.join(", "))
            };
            writeln!(
                out,
                "### {}. {} (`{}`, {}, {}{deps})\n",
                p.order,
                p.name,
                if p.dir.is_empty() { "." } else { &p.dir },
                p.runtime,
                count(p.test_files, "test file")
            )?;
            writeln!(
                out,
                "| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |"
            )?;
            writeln!(out, "| ---: | --- | --- | ---: | ---: | --- | --- |")?;
            let mut units: Vec<&UnitReport> =
                r.units.iter().filter(|u| u.package == p.name).collect();
            units.sort_by(|a, b| a.wave.cmp(&b.wave).then(b.readiness.cmp(&a.readiness)));
            for u in units {
                writeln!(
                    out,
                    "| {} | `{}` | {} | {} | {} | {} | {} |",
                    u.wave,
                    u.id,
                    status_label(u.status),
                    u.loc,
                    u.readiness,
                    u.bridge.label(),
                    top_risks(u, 2)
                )?;
            }
            writeln!(out)?;
        }
    }

    if !r.dependencies.is_empty() {
        writeln!(out, "## {} dependencies\n", r.language.registry())?;
        writeln!(out, "| Package | Units | Rust | Fit | Note |")?;
        writeln!(out, "| --- | ---: | --- | --- | --- |")?;
        for d in &r.dependencies {
            writeln!(
                out,
                "| `{}` | {} | {} | {} | {} |",
                d.name,
                d.used_by,
                d.crates.unwrap_or("?"),
                d.fit,
                d.note
            )?;
        }
        writeln!(out)?;
    }

    let blocked: Vec<&UnitReport> = r
        .units
        .iter()
        .filter(|u| u.status == Status::Blocked)
        .collect();
    if !blocked.is_empty() {
        writeln!(out, "## Blocked\n")?;
        for u in blocked {
            writeln!(
                out,
                "- `{}`: {}",
                u.id,
                u.notes.first().map_or("", String::as_str)
            )?;
        }
        writeln!(out)?;
    }

    let mut seen = std::collections::BTreeSet::new();
    for u in &r.units {
        seen.extend(u.risks.iter().map(|r| r.risk));
    }
    if seen.is_empty() {
        return Ok(());
    }
    writeln!(out, "## Risk guide\n")?;
    for risk in seen {
        writeln!(
            out,
            "- **{}** ({:?}): {}",
            risk.title(),
            risk.severity(),
            risk.guidance_for(r.language)
        )?;
    }
    Ok(())
}

pub(crate) fn count(n: usize, word: &str) -> String {
    if n == 1 {
        format!("1 {word}")
    } else {
        format!("{n} {word}s")
    }
}

fn unit_detail(out: &mut String, u: &UnitReport) -> std::fmt::Result {
    writeln!(out, "### `{}`\n", u.id)?;
    writeln!(
        out,
        "{} in {}, wave {}, priority {}, readiness {}, bridge **{}**.\n",
        count(u.loc, "line"),
        count(u.files.len(), "file"),
        u.wave,
        u.priority,
        u.readiness,
        u.bridge.label()
    )?;
    for note in &u.notes {
        writeln!(out, "- {note}")?;
    }
    for risk in &u.risks {
        writeln!(
            out,
            "- {} x{}: {}",
            risk.risk.title(),
            risk.count,
            risk.samples
                .iter()
                .map(|s| format!("`{s}`"))
                .collect::<Vec<_>>()
                .join(", ")
        )?;
    }
    writeln!(out)
}

fn unit<'r>(r: &'r Report, id: &str) -> Option<&'r UnitReport> {
    r.units.iter().find(|u| u.id == id)
}

fn top_risks(u: &UnitReport, n: usize) -> String {
    if u.risks.is_empty() {
        return "-".into();
    }
    u.risks
        .iter()
        .take(n)
        .map(|r| format!("{} ({})", r.risk.title(), r.count))
        .collect::<Vec<_>>()
        .join("; ")
}

fn status_label(status: Status) -> &'static str {
    status.label()
}

#[cfg(test)]
mod tests {
    use super::{count, markdown};
    use crate::lang::Lang;
    use crate::risks::Risk;

    #[test]
    fn one_is_singular_and_everything_else_plural() {
        assert_eq!(count(1, "line"), "1 line");
        assert_eq!(count(0, "line"), "0 lines");
        assert_eq!(count(2, "line"), "2 lines");
        assert_eq!(count(1, "hot function"), "1 hot function");
        assert_eq!(count(7, "hot function"), "7 hot functions");
    }

    #[test]
    fn python_risk_guide_describes_slicing_and_exceptions() {
        let root = crate::app::temp_dir("python-risk-guide").unwrap();
        std::fs::write(
            root.join("text.py"),
            "def head(s: str, n: int) -> str:\n    try:\n        return s[:n]\n    except ValueError:\n        raise\n",
        )
        .unwrap();
        let report = crate::analyze::analyze_lang(&root, crate::lang::Lang::Python).unwrap();
        std::fs::remove_dir_all(root).unwrap();

        let plan = markdown(&report, "Python text");
        let (_, guide) = plan.split_once("## Risk guide\n").unwrap();
        assert!(
            guide.contains("- **String offsets and slicing**"),
            "{guide}"
        );
        assert!(guide.contains("- **Exceptions**"), "{guide}");
        assert!(!guide.contains("JS"), "{guide}");
    }

    fn risk_guide(files: &[(&str, &str)], lang: Lang) -> String {
        let root = crate::app::temp_dir("risk-guide").unwrap();
        for (name, body) in files {
            std::fs::write(root.join(name), body).unwrap();
        }
        let report = crate::analyze::analyze_lang(&root, lang).unwrap();
        std::fs::remove_dir_all(root).unwrap();
        let plan = markdown(&report, "text");
        let (_, guide) = plan.split_once("## Risk guide\n").unwrap();
        guide.to_string()
    }

    fn entry<'a>(guide: &'a str, title: &str) -> &'a str {
        guide
            .lines()
            .find(|l| l.starts_with(&format!("- **{title}**")))
            .unwrap_or_else(|| panic!("no {title} in {guide}"))
    }

    const GO_DIV: &str =
        "package app\n\nfunc Div(a, b int) (int, error) {\n\treturn a / b, nil\n}\n";
    const PY_DIV: &str = "def half(a: int, b: int) -> int:\n    return a // b\n";

    #[test]
    fn go_division_guide_says_truncate_and_leaves_out_python_floor_division() {
        let guide = risk_guide(
            &[("go.mod", "module x\n\ngo 1.22\n"), ("a.go", GO_DIV)],
            Lang::Go,
        );
        let division = entry(&guide, "Division and modulo");
        assert!(division.contains("truncate"), "{division}");
        assert!(division.contains("`wrapping_div`"), "{division}");
        assert!(!division.contains("//"), "{division}");
        assert!(!division.contains("floor toward"), "{division}");
        assert!(!division.contains("Python"), "{division}");
    }

    #[test]
    fn python_division_guide_keeps_the_floor_fix() {
        let guide = risk_guide(&[("a.py", PY_DIV)], Lang::Python);
        let division = entry(&guide, "Division and modulo");
        assert!(
            division.contains("Python integer `//` and `%` floor"),
            "{division}"
        );
        assert!(division.contains("(a < 0) != (b < 0)"), "{division}");
        assert!(!division.contains("Ruby"), "{division}");
    }

    #[test]
    fn a_folder_with_go_and_python_gets_the_guide_of_the_language_analyzed() {
        let files = [
            ("go.mod", "module x\n\ngo 1.22\n"),
            ("a.go", GO_DIV),
            ("a.py", PY_DIV),
        ];
        let go = risk_guide(&files, Lang::Go);
        let python = risk_guide(&files, Lang::Python);
        assert!(!entry(&go, "Division and modulo").contains("//"), "{go}");
        assert!(
            entry(&python, "Division and modulo").contains("`//`"),
            "{python}"
        );
    }

    #[test]
    fn csharp_decimal_guide_leaves_out_javascript_number_advice() {
        let guide = risk_guide(
            &[(
                "Money.cs",
                "public static class Money\n{\n    public static decimal Double(decimal d) => d * 2;\n}\n",
            )],
            Lang::Csharp,
        );
        let number = entry(&guide, "Number semantics");
        assert!(number.contains("`decimal`"), "{number}");
        for js in ["parseInt", "toFixed", "Math.round", "js::", "JS numbers"] {
            assert!(!number.contains(js), "{js} in {number}");
        }
    }

    #[test]
    fn number_guide_names_the_language_that_raised_it() {
        let py = risk_guide(
            &[("a.py", "def mask(a: int) -> int:\n    return a & 255\n")],
            Lang::Python,
        );
        let number = entry(&py, "Number semantics");
        assert!(number.contains("Python ints have no width"), "{number}");
        assert!(!number.contains("parseInt"), "{number}");

        let php = risk_guide(
            &[(
                "a.php",
                "<?php\nfunction half($a, $b) { return $a / $b; }\n",
            )],
            Lang::Php,
        );
        let number = entry(&php, "Number semantics");
        assert!(number.contains("`7 / 2` is `3.5`"), "{number}");
        assert!(!number.contains("toFixed"), "{number}");

        let ts = risk_guide(
            &[("a.ts", "export const n = (s: string) => parseInt(s);\n")],
            Lang::Ts,
        );
        assert!(
            entry(&ts, "Number semantics").contains("js::number_to_string"),
            "{ts}"
        );
    }

    #[test]
    fn every_division_language_gets_text_for_its_own_semantics() {
        for lang in [Lang::Python, Lang::Ruby] {
            let text = Risk::DivisionSemantics.guidance_for(lang);
            assert!(text.contains("floor toward negative infinity"), "{text}");
            assert!(text.contains(lang.name()), "{text}");
        }
        for lang in [
            Lang::C,
            Lang::Go,
            Lang::Java,
            Lang::Kotlin,
            Lang::Csharp,
            Lang::Php,
        ] {
            let text = Risk::DivisionSemantics.guidance_for(lang);
            assert!(text.starts_with(lang.name()), "{text}");
            assert!(text.contains("truncate toward zero"), "{text}");
            assert!(
                !text.contains("//") && !text.contains("floor toward"),
                "{text}"
            );
        }
        for lang in [Lang::Go, Lang::Java, Lang::Kotlin, Lang::Csharp] {
            let text = Risk::DivisionSemantics.guidance_for(lang);
            assert!(text.contains("at the source's width"), "{text}");
        }
        let php = Risk::DivisionSemantics.guidance_for(Lang::Php);
        assert!(php.contains("then use `wrapping_rem`"), "{php}");
        let neutral = Risk::DivisionSemantics.guidance_for(Lang::Swift);
        assert_eq!(neutral, Risk::DivisionSemantics.guidance());
    }
}
