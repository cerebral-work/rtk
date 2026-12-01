//! Formats token counts and savings tables for terminal display.
//!
//! Eliminates duplication in gain.rs and cc_economics.rs by providing
//! a unified trait-based system for displaying daily/weekly/monthly data.

use crate::core::tracking::{DayStats, MonthStats, WeekStats, average_time_ms};
use crate::core::utils::format_tokens;
use std::fmt::Write as _;

/// Format duration in milliseconds to human-readable string
pub fn format_duration(ms: u64) -> String {
    if ms < 1000 {
        format!("{}ms", ms)
    } else if ms < 60_000 {
        format!("{:.1}s", ms as f64 / 1000.0)
    } else {
        let minutes = ms / 60_000;
        let seconds = (ms % 60_000) / 1000;
        format!("{}m{}s", minutes, seconds)
    }
}

/// Trait for period-based statistics that can be displayed in tables
pub trait PeriodStats {
    /// Icon for this period type (e.g., "D", "W", "M")
    fn icon() -> &'static str;

    /// Label for this period type (e.g., "Daily", "Weekly", "Monthly")
    fn label() -> &'static str;

    /// Period identifier (e.g., "2026-01-20", "01-20 → 01-26", "2026-01")
    fn period(&self) -> String;

    /// Number of commands in this period
    fn commands(&self) -> usize;

    /// Input tokens in this period
    fn input_tokens(&self) -> usize;

    /// Output tokens in this period
    fn output_tokens(&self) -> usize;

    /// Saved tokens in this period
    fn saved_tokens(&self) -> usize;

    /// Savings percentage
    fn savings_pct(&self) -> f64;

    /// Total execution time in milliseconds
    fn total_time_ms(&self) -> u64;

    /// Average execution time per timed command in milliseconds
    fn avg_time_ms(&self) -> u64;

    /// Commands whose execution time counts toward `total_time_ms`
    fn timed_commands(&self) -> usize;

    /// Period column width for alignment
    fn period_width() -> usize;

    /// Total separator line width
    fn separator_width() -> usize;
}

/// Format a period statistics table into a String.
///
/// When `deterministic` is true (RTK_DETERMINISTIC, estate TOD-287), run-varying
/// execution durations in the `Time` column (both per-period rows and `TOTAL`)
/// are pinned to `"-"` so repeated runs over the same token counts emit
/// byte-identical output.
pub(crate) fn format_period_table_with_mode<T: PeriodStats>(
    data: &[T],
    deterministic: bool,
) -> String {
    let mut out = String::new();
    if data.is_empty() {
        let _ = writeln!(out, "No {} data available.", T::label().to_lowercase());
        return out;
    }

    let period_width = T::period_width();
    let separator = "═".repeat(T::separator_width());

    let _ = writeln!(
        out,
        "\n{} {} Breakdown ({} {}s)",
        T::icon(),
        T::label(),
        data.len(),
        T::label().to_lowercase()
    );
    let _ = writeln!(out, "{}", separator);
    let _ = writeln!(
        out,
        "{:<width$} {:>7} {:>10} {:>10} {:>10} {:>7} {:>8}",
        match T::label() {
            "Weekly" => "Week",
            "Monthly" => "Month",
            _ => "Date",
        },
        "Cmds",
        "Input",
        "Output",
        "Saved",
        "Save%",
        "Time",
        width = period_width
    );
    let _ = writeln!(out, "{}", "─".repeat(T::separator_width()));

    for period in data {
        let time_cell = if deterministic {
            "-".to_string()
        } else {
            format_duration(period.avg_time_ms())
        };
        let _ = writeln!(
            out,
            "{:<width$} {:>7} {:>10} {:>10} {:>10} {:>6.1}% {:>8}",
            period.period(),
            period.commands(),
            format_tokens(period.input_tokens()),
            format_tokens(period.output_tokens()),
            format_tokens(period.saved_tokens()),
            period.savings_pct(),
            time_cell,
            width = period_width
        );
    }

    // Compute totals
    let total_cmds: usize = data.iter().map(|d| d.commands()).sum();
    let total_input: usize = data.iter().map(|d| d.input_tokens()).sum();
    let total_output: usize = data.iter().map(|d| d.output_tokens()).sum();
    let total_saved: usize = data.iter().map(|d| d.saved_tokens()).sum();
    let avg_pct = if total_input > 0 {
        (total_saved as f64 / total_input as f64) * 100.0
    } else {
        0.0
    };
    let avg_time = total_avg_time_ms(data);
    let total_time_cell = if deterministic {
        "-".to_string()
    } else {
        format_duration(avg_time)
    };

    let _ = writeln!(out, "{}", "─".repeat(T::separator_width()));
    let _ = writeln!(
        out,
        "{:<width$} {:>7} {:>10} {:>10} {:>10} {:>6.1}% {:>8}",
        "TOTAL",
        total_cmds,
        format_tokens(total_input),
        format_tokens(total_output),
        format_tokens(total_saved),
        avg_pct,
        total_time_cell,
        width = period_width
    );
    let _ = writeln!(out);
    out
}

/// Generic table printer for any period statistics
pub fn print_period_table<T: PeriodStats>(data: &[T]) {
    print!(
        "{}",
        format_period_table_with_mode(data, crate::core::deterministic::enabled())
    );
}

/// Mean exec time across all periods, weighted by each period's timed commands.
fn total_avg_time_ms<T: PeriodStats>(data: &[T]) -> u64 {
    let total_time: u64 = data.iter().map(|d| d.total_time_ms()).sum();
    let timed_cmds: usize = data.iter().map(|d| d.timed_commands()).sum();
    average_time_ms(total_time, timed_cmds)
}

// ── Trait Implementations ──

impl PeriodStats for DayStats {
    fn icon() -> &'static str {
        "D"
    }

    fn label() -> &'static str {
        "Daily"
    }

    fn period(&self) -> String {
        self.date.clone()
    }

    fn commands(&self) -> usize {
        self.commands
    }

    fn input_tokens(&self) -> usize {
        self.input_tokens
    }

    fn output_tokens(&self) -> usize {
        self.output_tokens
    }

    fn saved_tokens(&self) -> usize {
        self.saved_tokens
    }

    fn savings_pct(&self) -> f64 {
        self.savings_pct
    }

    fn total_time_ms(&self) -> u64 {
        self.total_time_ms
    }

    fn avg_time_ms(&self) -> u64 {
        self.avg_time_ms
    }

    fn timed_commands(&self) -> usize {
        self.timed_commands
    }

    fn period_width() -> usize {
        12
    }

    fn separator_width() -> usize {
        74
    }
}

impl PeriodStats for WeekStats {
    fn icon() -> &'static str {
        "W"
    }

    fn label() -> &'static str {
        "Weekly"
    }

    fn period(&self) -> String {
        let start = if self.week_start.len() > 5 {
            &self.week_start[5..]
        } else {
            &self.week_start
        };
        let end = if self.week_end.len() > 5 {
            &self.week_end[5..]
        } else {
            &self.week_end
        };
        format!("{} → {}", start, end)
    }

    fn commands(&self) -> usize {
        self.commands
    }

    fn input_tokens(&self) -> usize {
        self.input_tokens
    }

    fn output_tokens(&self) -> usize {
        self.output_tokens
    }

    fn saved_tokens(&self) -> usize {
        self.saved_tokens
    }

    fn savings_pct(&self) -> f64 {
        self.savings_pct
    }

    fn total_time_ms(&self) -> u64 {
        self.total_time_ms
    }

    fn avg_time_ms(&self) -> u64 {
        self.avg_time_ms
    }

    fn timed_commands(&self) -> usize {
        self.timed_commands
    }

    fn period_width() -> usize {
        22
    }

    fn separator_width() -> usize {
        82
    }
}

impl PeriodStats for MonthStats {
    fn icon() -> &'static str {
        "M"
    }

    fn label() -> &'static str {
        "Monthly"
    }

    fn period(&self) -> String {
        self.month.clone()
    }

    fn commands(&self) -> usize {
        self.commands
    }

    fn input_tokens(&self) -> usize {
        self.input_tokens
    }

    fn output_tokens(&self) -> usize {
        self.output_tokens
    }

    fn saved_tokens(&self) -> usize {
        self.saved_tokens
    }

    fn savings_pct(&self) -> f64 {
        self.savings_pct
    }

    fn total_time_ms(&self) -> u64 {
        self.total_time_ms
    }

    fn avg_time_ms(&self) -> u64 {
        self.avg_time_ms
    }

    fn timed_commands(&self) -> usize {
        self.timed_commands
    }

    fn period_width() -> usize {
        10
    }

    fn separator_width() -> usize {
        74
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_stats_trait() {
        let day = DayStats {
            date: "2026-01-20".to_string(),
            commands: 10,
            input_tokens: 1000,
            output_tokens: 500,
            saved_tokens: 200,
            savings_pct: 20.0,
            total_time_ms: 1500,
            avg_time_ms: 150,
            timed_commands: 10,
        };

        assert_eq!(day.period(), "2026-01-20");
        assert_eq!(day.commands(), 10);
        assert_eq!(day.saved_tokens(), 200);
        assert_eq!(day.avg_time_ms(), 150);
        assert_eq!(DayStats::icon(), "D");
        assert_eq!(DayStats::label(), "Daily");
    }

    #[test]
    fn test_week_stats_trait() {
        let week = WeekStats {
            week_start: "2026-01-20".to_string(),
            week_end: "2026-01-26".to_string(),
            commands: 50,
            input_tokens: 5000,
            output_tokens: 2500,
            saved_tokens: 1000,
            savings_pct: 40.0,
            total_time_ms: 5000,
            avg_time_ms: 100,
            timed_commands: 50,
        };

        assert_eq!(week.period(), "01-20 → 01-26");
        assert_eq!(week.avg_time_ms(), 100);
        assert_eq!(WeekStats::icon(), "W");
        assert_eq!(WeekStats::label(), "Weekly");
    }

    #[test]
    fn test_month_stats_trait() {
        let month = MonthStats {
            month: "2026-01".to_string(),
            commands: 200,
            input_tokens: 20000,
            output_tokens: 10000,
            saved_tokens: 5000,
            savings_pct: 50.0,
            total_time_ms: 20000,
            avg_time_ms: 100,
            timed_commands: 200,
        };

        assert_eq!(month.period(), "2026-01");
        assert_eq!(month.avg_time_ms(), 100);
        assert_eq!(MonthStats::icon(), "M");
        assert_eq!(MonthStats::label(), "Monthly");
    }

    #[test]
    fn test_print_period_table_empty() {
        let data: Vec<DayStats> = vec![];
        print_period_table(&data);
        // Should print "No daily data available."
    }

    #[test]
    fn test_print_period_table_with_data() {
        let data = vec![
            DayStats {
                date: "2026-01-20".to_string(),
                commands: 10,
                input_tokens: 1000,
                output_tokens: 500,
                saved_tokens: 200,
                savings_pct: 20.0,
                total_time_ms: 1500,
                avg_time_ms: 150,
                timed_commands: 10,
            },
            DayStats {
                date: "2026-01-21".to_string(),
                commands: 15,
                input_tokens: 1500,
                output_tokens: 750,
                saved_tokens: 300,
                savings_pct: 30.0,
                total_time_ms: 2250,
                avg_time_ms: 150,
                timed_commands: 15,
            },
        ];
        print_period_table(&data);
        // Should print table with 2 rows + total
    }

    // #4003: the TOTAL row averages over timed commands, like each period's own average.
    // Day 1 holds two 150 ms filtered commands plus an 11 h zero-input TUI session.
    #[test]
    fn test_total_avg_time_ignores_untimed_commands() {
        let data = vec![
            DayStats {
                date: "2026-01-20".to_string(),
                commands: 3,
                input_tokens: 1000,
                output_tokens: 500,
                saved_tokens: 500,
                savings_pct: 50.0,
                total_time_ms: 300,
                avg_time_ms: 150,
                timed_commands: 2,
            },
            DayStats {
                date: "2026-01-21".to_string(),
                commands: 2,
                input_tokens: 1000,
                output_tokens: 500,
                saved_tokens: 500,
                savings_pct: 50.0,
                total_time_ms: 300,
                avg_time_ms: 150,
                timed_commands: 2,
            },
        ];

        assert_eq!(total_avg_time_ms(&data), 150);
    }

    #[test]
    fn test_format_period_table_deterministic_pins_durations() {
        let fast = vec![
            DayStats {
                date: "2026-01-20".to_string(),
                commands: 10,
                input_tokens: 1000,
                output_tokens: 500,
                saved_tokens: 200,
                savings_pct: 20.0,
                total_time_ms: 1500,
                avg_time_ms: 150,
                timed_commands: 10,
            },
            DayStats {
                date: "2026-01-21".to_string(),
                commands: 15,
                input_tokens: 1500,
                output_tokens: 750,
                saved_tokens: 300,
                savings_pct: 30.0,
                total_time_ms: 2250,
                avg_time_ms: 150,
                timed_commands: 15,
            },
        ];
        let slow = vec![
            DayStats {
                date: "2026-01-20".to_string(),
                commands: 10,
                input_tokens: 1000,
                output_tokens: 500,
                saved_tokens: 200,
                savings_pct: 20.0,
                total_time_ms: 84_200,
                avg_time_ms: 8_420,
                timed_commands: 10,
            },
            DayStats {
                date: "2026-01-21".to_string(),
                commands: 15,
                input_tokens: 1500,
                output_tokens: 750,
                saved_tokens: 300,
                savings_pct: 30.0,
                total_time_ms: 185_000,
                avg_time_ms: 12_333,
                timed_commands: 15,
            },
        ];

        let det_fast = format_period_table_with_mode(&fast, true);
        let det_slow = format_period_table_with_mode(&slow, true);
        assert_eq!(
            det_fast, det_slow,
            "deterministic period table must be byte-identical across differing execution times"
        );
        assert!(!det_fast.contains("150ms"));
        assert!(!det_fast.contains("8.4s"));
        assert!(
            det_fast
                .lines()
                .any(|l| l.starts_with("2026-01-20") && l.trim_end().ends_with('-'))
        );
        assert!(
            det_fast
                .lines()
                .any(|l| l.starts_with("TOTAL") && l.trim_end().ends_with('-'))
        );

        let normal_fast = format_period_table_with_mode(&fast, false);
        let normal_slow = format_period_table_with_mode(&slow, false);
        assert_ne!(normal_fast, normal_slow);
        assert!(normal_fast.contains("150ms"));
        assert!(normal_slow.contains("8.4s"));
    }
}
