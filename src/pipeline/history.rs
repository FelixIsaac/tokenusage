use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};

use crate::types::{DailyRow, DateFilter, TokenCounts};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HistoryOverrideData {
    pub total_tokens: u64,
    pub cost_usd: f64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_creation_input_tokens: u64,
    pub cache_read_input_tokens: u64,
    #[serde(default)]
    pub models: Vec<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HistoryOverridesFile {
    #[serde(default)]
    pub monthly_overrides: BTreeMap<String, HistoryOverrideData>,
}

/// Resolve the path to `history_overrides.json` in user's config directory.
pub fn get_overrides_path() -> Option<PathBuf> {
    let home = dirs::home_dir()?;
    let p1 = home
        .join(".config")
        .join("tokenusage")
        .join("history_overrides.json");
    if p1.is_file() {
        return Some(p1);
    }
    let p2 = home
        .join(".config")
        .join("tu")
        .join("history_overrides.json");
    if p2.is_file() {
        return Some(p2);
    }
    Some(p1)
}

/// Resolve the path to SQLite `history.db`.
pub fn get_history_db_path() -> Option<PathBuf> {
    let home = dirs::home_dir()?;
    let dir = home.join(".config").join("tokenusage");
    let _ = fs::create_dir_all(&dir);
    Some(dir.join("history.db"))
}

/// Load overrides file if it exists.
pub fn load_overrides() -> HistoryOverridesFile {
    if let Some(path) = get_overrides_path() {
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(overrides) = serde_json::from_str::<HistoryOverridesFile>(&content) {
                return overrides;
            }
        }
    }
    HistoryOverridesFile::default()
}

use crate::cli::CommonArgs;
use crate::types::SourceKind;

pub fn infer_model_source(model: &str) -> Option<SourceKind> {
    let lower = model.to_lowercase();
    if lower.contains("claude") {
        Some(SourceKind::Claude)
    } else if lower.contains("gpt")
        || lower.contains("codex")
        || lower.contains("o1")
        || lower.contains("o3")
    {
        Some(SourceKind::Codex)
    } else if lower.contains("gemini") || lower.contains("gemma") {
        Some(SourceKind::Gemini)
    } else if lower.contains("grok") {
        Some(SourceKind::Grok)
    } else if lower.contains("opencode") {
        Some(SourceKind::OpenCode)
    } else {
        None
    }
}

/// Apply monthly overrides to generated report rows.
pub fn apply_monthly_overrides(rows: &mut Vec<DailyRow>, common: &CommonArgs) {
    let overrides = load_overrides();
    apply_monthly_overrides_with_data_and_filter(rows, &overrides, common);
}

#[allow(dead_code)]
pub fn apply_monthly_overrides_with_data(
    rows: &mut Vec<DailyRow>,
    overrides: &HistoryOverridesFile,
) {
    apply_monthly_overrides_with_data_and_filter(rows, overrides, &CommonArgs::default());
}

fn month_bounds(month_key: &str) -> Option<(chrono::NaiveDate, chrono::NaiveDate)> {
    use chrono::Datelike;
    let first_day =
        chrono::NaiveDate::parse_from_str(&format!("{month_key}-01"), "%Y-%m-%d").ok()?;
    let next_month = if first_day.month() == 12 {
        chrono::NaiveDate::from_ymd_opt(first_day.year() + 1, 1, 1)
    } else {
        chrono::NaiveDate::from_ymd_opt(first_day.year(), first_day.month() + 1, 1)
    };
    let last_day = next_month.and_then(|nm| nm.pred_opt()).unwrap_or(first_day);
    Some((first_day, last_day))
}

fn month_fully_covered(month_key: &str, filter: DateFilter) -> bool {
    let Some((first_day, last_day)) = month_bounds(month_key) else {
        return true;
    };
    filter.since.is_none_or(|since| since <= first_day)
        && filter.until.is_none_or(|until| until >= last_day)
}

fn week_in_range(w_start: chrono::NaiveDate, filter: DateFilter) -> bool {
    let w_end = w_start + chrono::TimeDelta::days(6);
    if let Some(since) = filter.since {
        if w_end < since {
            return false;
        }
    }
    if let Some(until) = filter.until {
        if w_start > until {
            return false;
        }
    }
    true
}

pub fn apply_monthly_overrides_with_data_and_filter(
    rows: &mut Vec<DailyRow>,
    overrides: &HistoryOverridesFile,
    common: &CommonArgs,
) {
    if overrides.monthly_overrides.is_empty() {
        return;
    }

    let filter = crate::pipeline::parse_common_filter(common).ok();
    let selected = common.selected_sources();
    let has_source_filter = !selected.is_empty();

    let mut added_any = false;
    for (month_key, data) in &overrides.monthly_overrides {
        if let Some(f) = filter {
            if !month_fully_covered(month_key, f) {
                continue;
            }
        }

        // If the user filtered by source, verify this override contains models from the selected sources
        if has_source_filter {
            let matches_source = data
                .models
                .iter()
                .any(|m| infer_model_source(m).is_some_and(|src| selected.contains(&src)));
            if !matches_source {
                continue;
            }
        }

        // Check if specific source exclusion flags are set
        if common.no_claude
            && data
                .models
                .iter()
                .all(|m| infer_model_source(m) == Some(SourceKind::Claude))
        {
            continue;
        }
        if common.no_codex
            && data
                .models
                .iter()
                .all(|m| infer_model_source(m) == Some(SourceKind::Codex))
        {
            continue;
        }
        if common.no_gemini
            && data
                .models
                .iter()
                .all(|m| infer_model_source(m) == Some(SourceKind::Gemini))
        {
            continue;
        }
        if common.no_grok
            && data
                .models
                .iter()
                .all(|m| infer_model_source(m) == Some(SourceKind::Grok))
        {
            continue;
        }
        if common.no_opencode
            && data
                .models
                .iter()
                .all(|m| infer_model_source(m) == Some(SourceKind::OpenCode))
        {
            continue;
        }
        if common.no_pi
            && data
                .models
                .iter()
                .all(|m| infer_model_source(m) == Some(SourceKind::Pi))
        {
            continue;
        }
        if common.no_muse
            && data
                .models
                .iter()
                .all(|m| infer_model_source(m) == Some(SourceKind::Muse))
        {
            continue;
        }

        let existing = rows.iter_mut().find(|r| r.date == *month_key);

        if let Some(row) = existing {
            if row.totals.total_tokens < data.total_tokens {
                row.totals = TokenCounts {
                    input_tokens: data.input_tokens,
                    cache_creation_input_tokens: data.cache_creation_input_tokens,
                    cache_read_input_tokens: data.cache_read_input_tokens,
                    output_tokens: data.output_tokens,
                    reasoning_output_tokens: 0,
                    total_tokens: data.total_tokens,
                    cost_usd: data.cost_usd,
                };
                for m in &data.models {
                    row.models
                        .entry(m.clone())
                        .or_insert(TokenCounts::default());
                }
                if row.sources.is_empty() {
                    row.sources
                        .insert("override".to_string(), row.totals.clone());
                }
            }
        } else {
            let mut models = BTreeMap::new();
            for m in &data.models {
                models.insert(m.clone(), TokenCounts::default());
            }
            let mut sources = BTreeMap::new();
            let totals = TokenCounts {
                input_tokens: data.input_tokens,
                cache_creation_input_tokens: data.cache_creation_input_tokens,
                cache_read_input_tokens: data.cache_read_input_tokens,
                output_tokens: data.output_tokens,
                reasoning_output_tokens: 0,
                total_tokens: data.total_tokens,
                cost_usd: data.cost_usd,
            };
            sources.insert("override".to_string(), totals.clone());

            rows.push(DailyRow {
                date: month_key.clone(),
                totals,
                models,
                sources,
                models_by_source: BTreeMap::new(),
                activity: None,
            });
            added_any = true;
        }
    }

    if added_any {
        rows.sort_by(|a, b| a.date.cmp(&b.date));
    }
}

/// Load recorded history from SQLite history.db.
pub fn load_daily_history() -> BTreeMap<String, HistoryOverrideData> {
    let mut map = BTreeMap::new();
    let Ok(conn) = init_history_db() else {
        return map;
    };
    let mut stmt = match conn.prepare(
        "SELECT date, input_tokens, cache_creation_tokens, cache_read_tokens, output_tokens, total_tokens, cost_usd FROM daily_history"
    ) {
        Ok(s) => s,
        Err(_) => return map,
    };
    let rows = match stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            HistoryOverrideData {
                input_tokens: row.get::<_, i64>(1)? as u64,
                cache_creation_input_tokens: row.get::<_, i64>(2)? as u64,
                cache_read_input_tokens: row.get::<_, i64>(3)? as u64,
                output_tokens: row.get::<_, i64>(4)? as u64,
                total_tokens: row.get::<_, i64>(5)? as u64,
                cost_usd: row.get::<_, f64>(6)?,
                models: vec![],
                note: None,
            },
        ))
    }) {
        Ok(r) => r,
        Err(_) => return map,
    };
    for r in rows.flatten() {
        map.insert(r.0, r.1);
    }
    map
}

use crate::ReportPeriod;
use crate::cli::WeekStart;
use crate::pipeline::week_start;

fn saved_counts(data: &HistoryOverrideData) -> TokenCounts {
    TokenCounts {
        input_tokens: data.input_tokens,
        cache_creation_input_tokens: data.cache_creation_input_tokens,
        cache_read_input_tokens: data.cache_read_input_tokens,
        output_tokens: data.output_tokens,
        reasoning_output_tokens: 0,
        total_tokens: data.total_tokens,
        cost_usd: data.cost_usd,
    }
}

/// Keeps the counts of whichever run saw more tokens, all columns together. Taking the highest of
/// each column would mix runs, and then the columns no longer add up to the total.
fn keep_larger_run(held: &mut TokenCounts, other: &TokenCounts) {
    let cost_usd = held.cost_usd.max(other.cost_usd);
    if other.total_tokens > held.total_tokens {
        let reasoning = held.reasoning_output_tokens.min(other.output_tokens);
        *held = other.clone();
        held.reasoning_output_tokens = held.reasoning_output_tokens.max(reasoning);
        held.cost_usd = cost_usd;
    }
}

/// Merge persisted daily history from SQLite history.db into current report rows.
pub fn merge_history_db(
    rows: &mut Vec<DailyRow>,
    period: ReportPeriod,
    common: &CommonArgs,
    start_of_week: WeekStart,
) {
    if common.no_history_db {
        return;
    }
    let map = load_daily_history();
    if map.is_empty() {
        return;
    }
    merge_history_db_with_map(rows, period, common, map, start_of_week);
}

pub fn merge_history_db_with_map(
    rows: &mut Vec<DailyRow>,
    period: ReportPeriod,
    common: &CommonArgs,
    map: BTreeMap<String, HistoryOverrideData>,
    start_of_week: WeekStart,
) {
    if common.no_history_db {
        return;
    }
    if map.is_empty() {
        return;
    }

    let selected = common.selected_sources();
    if !selected.is_empty() && selected.len() < SourceKind::all().len() {
        return;
    }
    if common.no_claude
        || common.no_codex
        || common.no_gemini
        || common.no_grok
        || common.no_opencode
        || common.no_pi
        || common.no_muse
    {
        return;
    }

    let filter = crate::pipeline::parse_common_filter(common).ok();

    let mut added_any = false;
    match period {
        ReportPeriod::Daily => {
            for (date_key, data) in map {
                if date_key.len() != 10 || date_key.contains('|') {
                    continue;
                }
                let Ok(day) = chrono::NaiveDate::parse_from_str(&date_key, "%Y-%m-%d") else {
                    continue;
                };
                if let Some(f) = filter {
                    if !f.allows(day) {
                        continue;
                    }
                }
                if let Some(row) = rows.iter_mut().find(|r| r.date == date_key) {
                    keep_larger_run(&mut row.totals, &saved_counts(&data));
                } else {
                    let totals = saved_counts(&data);
                    let mut sources = BTreeMap::new();
                    sources.insert("history.db".to_string(), totals.clone());
                    rows.push(DailyRow {
                        date: date_key,
                        totals,
                        models: BTreeMap::new(),
                        sources,
                        models_by_source: BTreeMap::new(),
                        activity: None,
                    });
                    added_any = true;
                }
            }
        }
        ReportPeriod::Monthly => {
            let mut monthly_db_direct: BTreeMap<String, TokenCounts> = BTreeMap::new();
            let mut monthly_db_daily_sums: BTreeMap<String, TokenCounts> = BTreeMap::new();

            for (date_key, data) in map {
                if date_key.contains('|') {
                    continue;
                }
                if date_key.len() == 7 && date_key.contains('-') {
                    if let Some(f) = filter {
                        if !month_fully_covered(&date_key, f) {
                            continue;
                        }
                    }
                    // Direct monthly row in history.db
                    let entry = monthly_db_direct.entry(date_key.clone()).or_default();
                    keep_larger_run(entry, &saved_counts(&data));
                } else if date_key.len() == 10 && date_key.contains('-') {
                    if let Ok(d) = chrono::NaiveDate::parse_from_str(&date_key, "%Y-%m-%d") {
                        if let Some(f) = filter {
                            if !f.allows(d) {
                                continue;
                            }
                        }
                        // Daily row to be summed by month
                        let month = date_key[..7].to_string();
                        let entry = monthly_db_daily_sums.entry(month).or_default();
                        entry.input_tokens += data.input_tokens;
                        entry.cache_creation_input_tokens += data.cache_creation_input_tokens;
                        entry.cache_read_input_tokens += data.cache_read_input_tokens;
                        entry.output_tokens += data.output_tokens;
                        entry.total_tokens += data.total_tokens;
                        entry.cost_usd += data.cost_usd;
                    }
                }
            }

            let mut all_months = monthly_db_direct
                .keys()
                .cloned()
                .collect::<std::collections::BTreeSet<_>>();
            for k in monthly_db_daily_sums.keys() {
                all_months.insert(k.clone());
            }

            for month_key in all_months {
                let direct = monthly_db_direct.get(&month_key);
                let daily_sum = monthly_db_daily_sums.get(&month_key);

                let mut db_totals = TokenCounts::default();
                if let Some(d) = direct {
                    keep_larger_run(&mut db_totals, d);
                }
                if let Some(ds) = daily_sum {
                    keep_larger_run(&mut db_totals, ds);
                }

                if let Some(row) = rows.iter_mut().find(|r| r.date == month_key) {
                    keep_larger_run(&mut row.totals, &db_totals);
                } else {
                    let mut sources = BTreeMap::new();
                    sources.insert("history.db".to_string(), db_totals.clone());
                    rows.push(DailyRow {
                        date: month_key,
                        totals: db_totals,
                        models: BTreeMap::new(),
                        sources,
                        models_by_source: BTreeMap::new(),
                        activity: None,
                    });
                    added_any = true;
                }
            }
        }
        ReportPeriod::Weekly => {
            let mut weekly_db: BTreeMap<String, TokenCounts> = BTreeMap::new();
            for (date_key, data) in map {
                if let Ok(d) = chrono::NaiveDate::parse_from_str(&date_key, "%Y-%m-%d") {
                    if let Some(f) = filter {
                        if !f.allows(d) {
                            continue;
                        }
                    }
                    let w_start = week_start(d, start_of_week);
                    if let Some(f) = filter {
                        if !week_in_range(w_start, f) {
                            continue;
                        }
                    }
                    let week_key = format!("{}", w_start.format("%Y-%m-%d"));
                    let entry = weekly_db.entry(week_key).or_default();
                    entry.input_tokens += data.input_tokens;
                    entry.cache_creation_input_tokens += data.cache_creation_input_tokens;
                    entry.cache_read_input_tokens += data.cache_read_input_tokens;
                    entry.output_tokens += data.output_tokens;
                    entry.total_tokens += data.total_tokens;
                    entry.cost_usd += data.cost_usd;
                }
            }
            for (week_key, db_totals) in weekly_db {
                if let Some(row) = rows.iter_mut().find(|r| r.date == week_key) {
                    keep_larger_run(&mut row.totals, &db_totals);
                } else {
                    let mut sources = BTreeMap::new();
                    sources.insert("history.db".to_string(), db_totals.clone());
                    rows.push(DailyRow {
                        date: week_key,
                        totals: db_totals,
                        models: BTreeMap::new(),
                        sources,
                        models_by_source: BTreeMap::new(),
                        activity: None,
                    });
                    added_any = true;
                }
            }
        }
    }

    if added_any {
        rows.sort_by(|a, b| a.date.cmp(&b.date));
    }
}

/// Initialize SQLite history.db table schema if needed.
pub fn init_history_db() -> Result<Connection> {
    let path = get_history_db_path().context("Could not locate home directory for history.db")?;
    let conn = Connection::open(path)?;
    let _ = conn.execute_batch(
        "PRAGMA journal_mode=WAL;
         PRAGMA synchronous=NORMAL;
         PRAGMA mmap_size=67108864;
         PRAGMA busy_timeout=3000;",
    );
    create_history_table(&conn)?;
    Ok(conn)
}

fn create_history_table(conn: &Connection) -> Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS daily_history (
            date TEXT PRIMARY KEY,
            input_tokens INTEGER NOT NULL,
            cache_creation_tokens INTEGER NOT NULL,
            cache_read_tokens INTEGER NOT NULL,
            output_tokens INTEGER NOT NULL,
            total_tokens INTEGER NOT NULL,
            cost_usd REAL NOT NULL,
            updated_at TEXT NOT NULL
        )",
        [],
    )?;
    Ok(())
}

/// Persist current report rows to history.db SQLite.
pub fn persist_report_rows(rows: &[DailyRow]) -> Result<()> {
    if rows.is_empty() {
        return Ok(());
    }
    let Ok(mut conn) = init_history_db() else {
        return Ok(());
    };
    persist_rows(&mut conn, rows)
}

fn persist_rows(conn: &mut Connection, rows: &[DailyRow]) -> Result<()> {
    let now = chrono::Utc::now().to_rfc3339();

    let Ok(tx) = conn.transaction() else {
        return Ok(());
    };

    // The columns of a day come from one run, the one that saw the most tokens.
    let mut stmt = tx.prepare(
        "INSERT INTO daily_history (date, input_tokens, cache_creation_tokens, cache_read_tokens, output_tokens, total_tokens, cost_usd, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT(date) DO UPDATE SET
            input_tokens = CASE WHEN excluded.total_tokens >= total_tokens THEN excluded.input_tokens ELSE input_tokens END,
            cache_creation_tokens = CASE WHEN excluded.total_tokens >= total_tokens THEN excluded.cache_creation_tokens ELSE cache_creation_tokens END,
            cache_read_tokens = CASE WHEN excluded.total_tokens >= total_tokens THEN excluded.cache_read_tokens ELSE cache_read_tokens END,
            output_tokens = CASE WHEN excluded.total_tokens >= total_tokens THEN excluded.output_tokens ELSE output_tokens END,
            total_tokens = MAX(total_tokens, excluded.total_tokens),
            cost_usd = MAX(cost_usd, excluded.cost_usd),
            updated_at = excluded.updated_at",
    )?;

    for row in rows {
        // Skip instance-prefixed keys like "project | 2026-08-10" to keep daily_history clean
        if row.date.contains('|') {
            continue;
        }
        let _ = stmt.execute(params![
            row.date,
            row.totals.input_tokens as i64,
            row.totals.cache_creation_input_tokens as i64,
            row.totals.cache_read_input_tokens as i64,
            row.totals.output_tokens as i64,
            row.totals.total_tokens as i64,
            row.totals.cost_usd,
            now
        ]);
    }
    drop(stmt);
    let _ = tx.commit();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_day_comes_from_one_run_and_adds_up() {
        let counts = |[input, write, read, output]: [u64; 4], cost_usd: f64| TokenCounts {
            input_tokens: input,
            cache_creation_input_tokens: write,
            cache_read_input_tokens: read,
            output_tokens: output,
            reasoning_output_tokens: 0,
            total_tokens: input + write + read + output,
            cost_usd,
        };
        let adds_up = |t: &TokenCounts| t.prompt_tokens() + t.output_tokens == t.total_tokens;
        let small = counts([90, 10, 100, 5], 2.0);
        let large = counts([5, 20, 400, 9], 1.5);

        // In the file, in either order, and again with the same numbers.
        for runs in [[&small, &large, &large], [&large, &small, &small]] {
            let mut conn = Connection::open_in_memory().unwrap();
            create_history_table(&conn).unwrap();
            for totals in runs {
                let row = DailyRow {
                    date: "2026-10-01".to_string(),
                    totals: totals.clone(),
                    models: BTreeMap::new(),
                    sources: BTreeMap::new(),
                    models_by_source: BTreeMap::new(),
                    activity: None,
                };
                persist_rows(&mut conn, &[row]).unwrap();
            }
            let saved: (i64, i64, i64, i64, i64, f64) = conn
                .query_row(
                    "SELECT input_tokens, cache_creation_tokens, cache_read_tokens, output_tokens, total_tokens, cost_usd FROM daily_history",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
                )
                .unwrap();
            assert_eq!(saved, (5, 20, 400, 9, 434, 2.0));
        }

        // And on screen.
        let mut shown = small.clone();
        keep_larger_run(&mut shown, &large);
        assert!(adds_up(&shown));
        assert_eq!((shown.total_tokens, shown.cost_usd), (434, 2.0));
        keep_larger_run(&mut shown, &small);
        assert_eq!(shown.input_tokens, 5);
    }

    #[test]
    fn test_apply_monthly_overrides_updates_lower_row() {
        let mut overrides = HistoryOverridesFile::default();
        overrides.monthly_overrides.insert(
            "2026-03".to_string(),
            HistoryOverrideData {
                total_tokens: 1548396561,
                cost_usd: 1255.63,
                input_tokens: 3001404,
                output_tokens: 2566587,
                cache_creation_input_tokens: 111025080,
                cache_read_input_tokens: 1431803490,
                models: vec!["claude-opus-4-6".to_string()],
                note: None,
            },
        );

        let mut rows = vec![DailyRow {
            date: "2026-03".to_string(),
            totals: TokenCounts {
                input_tokens: 100,
                cache_creation_input_tokens: 0,
                cache_read_input_tokens: 0,
                output_tokens: 10,
                reasoning_output_tokens: 0,
                total_tokens: 110,
                cost_usd: 1.0,
            },
            models: BTreeMap::new(),
            sources: BTreeMap::new(),
            models_by_source: BTreeMap::new(),
            activity: None,
        }];

        apply_monthly_overrides_with_data(&mut rows, &overrides);

        let row_2026_03 = rows.iter().find(|r| r.date == "2026-03").unwrap();
        assert_eq!(row_2026_03.totals.total_tokens, 1548396561);
        assert_eq!(row_2026_03.totals.cost_usd, 1255.63);
        assert!(row_2026_03.sources.contains_key("override"));
    }

    #[test]
    fn test_merge_history_db_daily_respects_since_and_until() {
        let mut map = BTreeMap::new();
        map.insert(
            "2026-01-09".to_string(),
            HistoryOverrideData {
                total_tokens: 1000,
                cost_usd: 0.05,
                input_tokens: 500,
                output_tokens: 500,
                ..Default::default()
            },
        );
        map.insert(
            "2026-07-28".to_string(),
            HistoryOverrideData {
                total_tokens: 2000,
                cost_usd: 0.10,
                input_tokens: 1000,
                output_tokens: 1000,
                ..Default::default()
            },
        );
        map.insert(
            "2026-08-15".to_string(),
            HistoryOverrideData {
                total_tokens: 3000,
                cost_usd: 0.15,
                input_tokens: 1500,
                output_tokens: 1500,
                ..Default::default()
            },
        );

        let mut rows = Vec::new();
        let common = CommonArgs {
            since: Some("2026-07-28".to_string()),
            until: Some("2026-08-01".to_string()),
            ..Default::default()
        };

        merge_history_db_with_map(
            &mut rows,
            ReportPeriod::Daily,
            &common,
            map,
            WeekStart::default(),
        );

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].date, "2026-07-28");
        assert_eq!(rows[0].totals.total_tokens, 2000);
    }

    #[test]
    fn test_merge_history_db_monthly_respects_since_and_until() {
        let mut map = BTreeMap::new();
        map.insert(
            "2026-01-09".to_string(),
            HistoryOverrideData {
                total_tokens: 1000,
                cost_usd: 0.05,
                ..Default::default()
            },
        );
        map.insert(
            "2026-08-10".to_string(),
            HistoryOverrideData {
                total_tokens: 2000,
                cost_usd: 0.10,
                ..Default::default()
            },
        );

        let mut rows = Vec::new();
        let common = CommonArgs {
            since: Some("2026-07-28".to_string()),
            ..Default::default()
        };

        merge_history_db_with_map(
            &mut rows,
            ReportPeriod::Monthly,
            &common,
            map,
            WeekStart::default(),
        );

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].date, "2026-08");
        assert_eq!(rows[0].totals.total_tokens, 2000);
    }

    #[test]
    fn test_merge_history_db_weekly_respects_since_and_until() {
        let mut map = BTreeMap::new();
        map.insert(
            "2026-01-09".to_string(),
            HistoryOverrideData {
                total_tokens: 1000,
                cost_usd: 0.05,
                ..Default::default()
            },
        );
        map.insert(
            "2026-08-10".to_string(),
            HistoryOverrideData {
                total_tokens: 2000,
                cost_usd: 0.10,
                ..Default::default()
            },
        );

        let mut rows = Vec::new();
        let common = CommonArgs {
            since: Some("2026-08-01".to_string()),
            until: Some("2026-08-15".to_string()),
            ..Default::default()
        };

        merge_history_db_with_map(
            &mut rows,
            ReportPeriod::Weekly,
            &common,
            map,
            WeekStart::Sunday,
        );

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].date, "2026-08-09");
        assert_eq!(rows[0].totals.total_tokens, 2000);
    }

    #[test]
    fn test_apply_monthly_overrides_respects_since_and_until() {
        let mut overrides = HistoryOverridesFile::default();
        overrides.monthly_overrides.insert(
            "2026-01".to_string(),
            HistoryOverrideData {
                total_tokens: 5000,
                cost_usd: 10.0,
                ..Default::default()
            },
        );
        overrides.monthly_overrides.insert(
            "2026-08".to_string(),
            HistoryOverrideData {
                total_tokens: 9000,
                cost_usd: 20.0,
                ..Default::default()
            },
        );

        let mut rows = Vec::new();
        let common = CommonArgs {
            since: Some("2026-07-01".to_string()),
            ..Default::default()
        };

        apply_monthly_overrides_with_data_and_filter(&mut rows, &overrides, &common);

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].date, "2026-08");
        assert_eq!(rows[0].totals.total_tokens, 9000);
    }

    #[test]
    fn test_partial_month_filter_does_not_leak_whole_month_history_or_overrides() {
        let mut map = BTreeMap::new();
        map.insert(
            "2026-08".to_string(),
            HistoryOverrideData {
                total_tokens: 9_000_000,
                cost_usd: 2800.0,
                ..Default::default()
            },
        );
        map.insert(
            "2026-08-30".to_string(),
            HistoryOverrideData {
                total_tokens: 1_000,
                cost_usd: 1.5,
                ..Default::default()
            },
        );
        map.insert(
            "2026-08-31".to_string(),
            HistoryOverrideData {
                total_tokens: 2_000,
                cost_usd: 2.5,
                ..Default::default()
            },
        );

        let mut rows = Vec::new();
        let common = CommonArgs {
            since: Some("2026-08-30".to_string()),
            until: Some("2026-09-30".to_string()),
            ..Default::default()
        };
        merge_history_db_with_map(
            &mut rows,
            ReportPeriod::Monthly,
            &common,
            map,
            WeekStart::default(),
        );
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].date, "2026-08");
        assert_eq!(rows[0].totals.total_tokens, 3_000);
        assert!((rows[0].totals.cost_usd - 4.0).abs() < 1e-9);

        let mut overrides = HistoryOverridesFile::default();
        overrides.monthly_overrides.insert(
            "2026-08".to_string(),
            HistoryOverrideData {
                total_tokens: 9_000_000,
                cost_usd: 2800.0,
                ..Default::default()
            },
        );
        apply_monthly_overrides_with_data_and_filter(&mut rows, &overrides, &common);
        assert_eq!(rows[0].totals.total_tokens, 3_000);
    }
}
