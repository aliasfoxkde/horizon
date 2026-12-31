use super::{Group, Item, Page, Row, Sheet, Value, lang};
use std::sync::Arc;

pub(super) const NAME: &str = "Graphics Benchmark";
pub(super) const ABOUT: &str =
    "Find which graphics settings run best on this computer. Results stay on this computer.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// An action on the benchmark page.
pub enum BenchmarkAction {
    /// A quick benchmark.
    Quick,
    /// A thorough one.
    Thorough,
    /// Apply the changes.
    Apply,
    /// Undo them.
    Undo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// A row of the benchmark page.
pub enum BenchmarkRow {
    /// An action row.
    Action(BenchmarkAction),
    /// A result row, by index.
    Result(usize),
    /// The status row.
    Status,
    /// A change row, by index.
    Change(usize),
}

#[derive(Clone, Debug, Default)]
/// What the benchmark page shows.
pub struct BenchmarkView {
    /// The status line.
    pub status: &'static str,
    /// Whether it can start.
    pub can_start: bool,
    /// Whether changes can be applied.
    pub can_apply: bool,
    /// Whether they can be undone.
    pub can_undo: bool,
    /// The results.
    pub results: Vec<BenchmarkResult>,
    /// The changes it would make.
    pub changes: Vec<BenchmarkChange>,
}

#[derive(Clone, Debug)]
/// One benchmark's result.
pub struct BenchmarkResult {
    /// The group benchmarked.
    pub group: &'static str,
    /// The candidate profile.
    pub candidate: String,
    /// The profile measured.
    pub profile: String,
    /// Its outcome.
    pub outcome: BenchmarkOutcome,
}

#[derive(Clone, Debug)]
/// How one benchmark ended.
pub enum BenchmarkOutcome {
    /// Not run yet.
    Pending,
    /// It failed, with a reason.
    Failed(&'static str),
    /// It was measured.
    Measured {
        /// The average frames per second.
        average: f64,
        /// The lowest.
        low: f64,
        /// The load time, in milliseconds.
        load_ms: f64,
        /// The score.
        score: f64,
    },
}

#[derive(Clone, Debug)]
/// One setting the benchmark would change.
pub struct BenchmarkChange {
    /// The setting.
    pub setting: &'static str,
    /// Its value before.
    pub before: String,
    /// Its value after.
    pub after: String,
}

pub(super) fn sheet(view: &Arc<BenchmarkView>) -> Sheet<Page, Item> {
    use BenchmarkAction::*;
    let action = |which, name, help, id, live| {
        let mut row = Row::new(
            Item::Benchmark(BenchmarkRow::Action(which)),
            lang::get(name),
            Value::Press,
        )
        .about(lang::get(help))
        .live(live);
        row.agent_id = Some(id);
        row
    };
    let prefixed = |id, name: &str, value| Row::new(Item::Benchmark(id), lang::get(name), value);
    let mut controls = vec![
        prefixed(
            BenchmarkRow::Status,
            "Benchmark status",
            Value::Read(lang::get(view.status)),
        ),
        action(
            Quick,
            "Find my best settings",
            "Run each fixed scene once per candidate. This can take several minutes.",
            "graphics-benchmark-quick",
            view.can_start,
        ),
        action(
            Thorough,
            "Run thorough benchmark",
            "Measure each fixed scene twice per candidate. This takes longer.",
            "graphics-benchmark-thorough",
            view.can_start,
        ),
        action(
            Apply,
            "Apply recommended settings",
            "Only the settings shown below change. A different graphics API takes effect the next time you start Horizon.",
            "graphics-benchmark-apply",
            view.can_apply,
        ),
        action(
            Undo,
            "Undo benchmark settings",
            "Restore the settings from before the last recommendation was applied.",
            "graphics-benchmark-undo",
            view.can_undo,
        ),
    ];
    if !view.changes.is_empty() {
        controls.extend(view.changes.iter().enumerate().map(|(i, change)| {
            prefixed(
                BenchmarkRow::Change(i),
                change.setting,
                Value::Read(lang::tr("%s → %s", &[&change.before, &change.after])),
            )
        }));
    }
    let results = view
        .results
        .iter()
        .enumerate()
        .map(|(i, result)| {
            let value = match result.outcome {
                BenchmarkOutcome::Pending => lang::get("Measuring…"),
                BenchmarkOutcome::Failed(reason) => lang::get(reason),
                BenchmarkOutcome::Measured {
                    average,
                    low,
                    load_ms,
                    score,
                } => lang::tr(
                    "%s FPS · %s low · %s ms · %s score",
                    &[
                        &format!("{average:.1}"),
                        &format!("{low:.1}"),
                        &format!("{load_ms:.0}"),
                        &format!("{score:.3}"),
                    ],
                ),
            };
            Row::new(
                Item::Benchmark(BenchmarkRow::Result(i)),
                lang::tr("%s: %s", &[&lang::get(result.group), &result.candidate]),
                Value::Read(value),
            )
            .about(lang::tr(
                "Settings: %s. Results: average FPS, 1%% low FPS, loading time, and relative score.",
                &[&result.profile],
            ))
        })
        .collect();
    Sheet {
        id: Page::Benchmark,
        name: lang::get(NAME),
        about: lang::get(ABOUT),
        warning: None,
        groups: vec![
            Group {
                name: "Benchmark controls",
                rows: controls,
            },
            Group {
                name: "Trial comparison",
                rows: results,
            },
        ],
        listed: true,
        heading: None,
    }
}
