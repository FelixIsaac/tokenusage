use super::live::resolve_live_block_bounds;
use super::official::{
    extract_flag_value, normalize_official_used_percent, parse_antigravity_command_model_configs,
    parse_antigravity_reset_time, parse_antigravity_user_status, select_antigravity_models,
};
use super::parsing::{dedupe_opencode_events, hydrate_cached_events};
use super::statusline::active_block_summary_for_bounds;
use super::*;
use crate::types::ParseStatsAtomic;
use chrono::TimeZone;
use std::path::PathBuf;

fn utc_dt(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(year, month, day, hour, minute, second)
        .single()
        .unwrap()
}

fn test_event(ts: DateTime<Utc>, source: SourceKind, total_tokens: u64) -> UsageEvent {
    UsageEvent {
        timestamp: ts,
        source,
        model: "gpt-5.3-codex".to_string().into(),
        session: "s".to_string().into(),
        project: None,
        file_path: "/tmp/log.jsonl".to_string().into(),
        usage: UsageAccumulator {
            input_tokens: total_tokens,
            ..UsageAccumulator::default()
        },
    }
}

#[test]
fn calendar_trend_excludes_the_open_month_and_handles_zero_cost() {
    let rows = [
        ("2026-09", 100, 0.0),
        ("2026-10", 120, 2.0),
        ("2026-11", 10, 0.1),
    ]
    .map(|(date, total_tokens, cost_usd)| DailyRow {
        date: date.to_string(),
        totals: TokenCounts {
            total_tokens,
            cost_usd,
            ..Default::default()
        },
        models: BTreeMap::new(),
        sources: BTreeMap::new(),
        models_by_source: BTreeMap::new(),
        activity: None,
    });
    let trend = commands::calendar_trend(
        &rows,
        ReportPeriod::Monthly,
        false,
        DateFilter {
            since: None,
            until: None,
        },
        NaiveDate::from_ymd_opt(2026, 11, 18).unwrap(),
    )
    .unwrap();

    assert_eq!(trend.previous.date, "2026-09");
    assert_eq!(trend.latest.date, "2026-10");
    assert_eq!(trend.token_change_pct, Some(20.0));
    assert_eq!(trend.cost_change_pct, None);
}

#[test]
fn normalize_official_percent_treats_one_as_percent_not_ratio() {
    assert!((normalize_official_used_percent(0.82) - 82.0).abs() < f64::EPSILON);
    assert!((normalize_official_used_percent(82.0) - 82.0).abs() < f64::EPSILON);
    assert!((normalize_official_used_percent(1.0) - 1.0).abs() < f64::EPSILON);
}

#[test]
fn resolve_live_bounds_aligns_to_official_reset_window() {
    let now = utc_dt(2026, 3, 3, 16, 7, 36);
    let official = OfficialCodexSnapshot {
        plan_type: Some("pro".to_string()),
        primary_used_percent: Some(99.0),
        secondary_used_percent: Some(82.0),
        primary_window_mins: Some(300),
        secondary_window_mins: Some(10080),
        primary_resets_at: Some(utc_dt(2026, 3, 3, 20, 59, 47).timestamp()),
        secondary_resets_at: Some(utc_dt(2026, 3, 10, 10, 59, 47).timestamp()),
    };

    let (start, end, window_secs) = resolve_live_block_bounds(
        now,
        5 * 3600,
        Some(SourceKind::Codex),
        Some(&official),
        None,
    );

    assert_eq!(window_secs, 5 * 3600);
    assert_eq!(start, utc_dt(2026, 3, 3, 15, 59, 47).timestamp());
    assert_eq!(end, utc_dt(2026, 3, 3, 20, 59, 47).timestamp());
    assert!(now.timestamp() >= start && now.timestamp() < end);
}

#[test]
fn resolve_live_bounds_rolls_old_reset_forward_to_current_session() {
    let now = utc_dt(2026, 3, 3, 16, 7, 36);
    let stale = OfficialCodexSnapshot {
        plan_type: Some("pro".to_string()),
        primary_used_percent: Some(99.0),
        secondary_used_percent: Some(82.0),
        primary_window_mins: Some(300),
        secondary_window_mins: Some(10080),
        // previous session boundary; function should advance it.
        primary_resets_at: Some(utc_dt(2026, 3, 3, 10, 59, 47).timestamp()),
        secondary_resets_at: None,
    };

    let (start, end, window_secs) =
        resolve_live_block_bounds(now, 5 * 3600, Some(SourceKind::Codex), Some(&stale), None);

    assert_eq!(window_secs, 5 * 3600);
    assert_eq!(start, utc_dt(2026, 3, 3, 15, 59, 47).timestamp());
    assert_eq!(end, utc_dt(2026, 3, 3, 20, 59, 47).timestamp());
}

#[test]
fn active_block_summary_for_bounds_only_counts_events_in_current_window() {
    let now = utc_dt(2026, 3, 3, 16, 30, 0);
    let block_start = utc_dt(2026, 3, 3, 15, 59, 47).timestamp();
    let block_end = utc_dt(2026, 3, 3, 20, 59, 47).timestamp();

    let events = vec![
        // previous window event, must be excluded
        test_event(utc_dt(2026, 3, 3, 15, 30, 0), SourceKind::Codex, 900),
        // current window events
        test_event(utc_dt(2026, 3, 3, 16, 0, 0), SourceKind::Codex, 100),
        test_event(utc_dt(2026, 3, 3, 16, 10, 0), SourceKind::Codex, 300),
    ];

    let summary = active_block_summary_for_bounds(&events, now, block_start, block_end)
        .expect("expected active summary for current window");

    assert_eq!(summary.totals.total_tokens, 400);
    assert_eq!(summary.dominant_source, Some(SourceKind::Codex));
    assert!(summary.remaining_minutes >= 0);
}

// ---- Antigravity tests ----

#[test]
fn parse_antigravity_user_status_response() {
    let json = serde_json::json!({
        "code": 0,
        "userStatus": {
            "email": "test@example.com",
            "planStatus": {
                "planInfo": {
                    "planName": "pro",
                    "planDisplayName": "Pro Plan",
                    "displayName": "Pro",
                    "productName": "Antigravity Pro",
                    "planShortName": "pro"
                }
            },
            "cascadeModelConfigData": {
                "clientModelConfigs": [
                    {
                        "label": "Claude 4 Sonnet",
                        "modelOrAlias": { "model": "claude-4-sonnet" },
                        "quotaInfo": {
                            "remainingFraction": 0.75,
                            "resetTime": "1709500800"
                        }
                    },
                    {
                        "label": "Gemini Pro Low",
                        "modelOrAlias": { "model": "gemini-pro" },
                        "quotaInfo": {
                            "remainingFraction": 0.50,
                            "resetTime": "1709500800"
                        }
                    },
                    {
                        "label": "Gemini 2.5 Flash",
                        "modelOrAlias": { "model": "gemini-flash" },
                        "quotaInfo": {
                            "remainingFraction": 0.90
                        }
                    }
                ]
            }
        }
    });

    let snapshot = parse_antigravity_user_status(&json).unwrap();
    assert_eq!(snapshot.plan_type.as_deref(), Some("Pro Plan"));
    assert_eq!(snapshot.account_email.as_deref(), Some("test@example.com"));
    assert_eq!(snapshot.models.len(), 3);

    // Claude is primary (25% used)
    assert!((snapshot.primary_used_percent.unwrap() - 25.0).abs() < 0.01);
    assert_eq!(snapshot.primary_label.as_deref(), Some("Claude 4 Sonnet"));

    // Gemini Pro Low is secondary (50% used)
    assert!((snapshot.secondary_used_percent.unwrap() - 50.0).abs() < 0.01);
    assert_eq!(snapshot.secondary_label.as_deref(), Some("Gemini Pro Low"));

    // Gemini Flash is tertiary (10% used)
    assert!((snapshot.tertiary_used_percent.unwrap() - 10.0).abs() < 0.01);
    assert_eq!(snapshot.tertiary_label.as_deref(), Some("Gemini 2.5 Flash"));
}

#[test]
fn parse_antigravity_command_model_response() {
    let json = serde_json::json!({
        "code": "ok",
        "clientModelConfigs": [
            {
                "label": "GPT-4o",
                "modelOrAlias": { "model": "gpt-4o" },
                "quotaInfo": {
                    "remainingFraction": 0.30
                }
            }
        ]
    });

    let snapshot = parse_antigravity_command_model_configs(&json).unwrap();
    assert!(snapshot.plan_type.is_none());
    assert!(snapshot.account_email.is_none());
    assert_eq!(snapshot.models.len(), 1);
    // Fallback: single model becomes primary
    assert!((snapshot.primary_used_percent.unwrap() - 70.0).abs() < 0.01);
    assert_eq!(snapshot.primary_label.as_deref(), Some("GPT-4o"));
}

#[test]
fn select_antigravity_models_prioritises_correctly() {
    let models = vec![
        AntigravityModelQuotaSnapshot {
            label: "Gemini 2.5 Flash".to_string(),
            model_id: "gemini-flash".to_string(),
            remaining_fraction: Some(0.9),
            reset_time: None,
        },
        AntigravityModelQuotaSnapshot {
            label: "Claude 4 Sonnet".to_string(),
            model_id: "claude-4-sonnet".to_string(),
            remaining_fraction: Some(0.5),
            reset_time: None,
        },
        AntigravityModelQuotaSnapshot {
            label: "Gemini Pro Low".to_string(),
            model_id: "gemini-pro-low".to_string(),
            remaining_fraction: Some(0.3),
            reset_time: None,
        },
    ];

    let ordered = select_antigravity_models(&models);
    assert_eq!(ordered.len(), 3);
    assert_eq!(ordered[0].label, "Claude 4 Sonnet");
    assert_eq!(ordered[1].label, "Gemini Pro Low");
    assert_eq!(ordered[2].label, "Gemini 2.5 Flash");
}

#[test]
fn select_antigravity_models_fallback_sorts_by_remaining() {
    let models = vec![
        AntigravityModelQuotaSnapshot {
            label: "Model A".to_string(),
            model_id: "a".to_string(),
            remaining_fraction: Some(0.8),
            reset_time: None,
        },
        AntigravityModelQuotaSnapshot {
            label: "Model B".to_string(),
            model_id: "b".to_string(),
            remaining_fraction: Some(0.2),
            reset_time: None,
        },
    ];

    let ordered = select_antigravity_models(&models);
    assert_eq!(ordered[0].label, "Model B"); // 0.2 remaining = lowest first
    assert_eq!(ordered[1].label, "Model A");
}

#[test]
fn extract_flag_value_works() {
    let cmd = "/path/to/language_server_macos --csrf_token=abc123 --extension_server_port 42150 --app_data_dir antigravity";
    assert_eq!(
        extract_flag_value("--csrf_token", cmd),
        Some("abc123".to_string())
    );
    assert_eq!(
        extract_flag_value("--extension_server_port", cmd),
        Some("42150".to_string())
    );
    assert_eq!(
        extract_flag_value("--app_data_dir", cmd),
        Some("antigravity".to_string())
    );
    assert_eq!(extract_flag_value("--nonexistent", cmd), None);
}

#[test]
fn parse_antigravity_reset_time_iso8601() {
    let ts = parse_antigravity_reset_time("2024-03-04T12:00:00Z");
    assert!(ts.is_some());
    assert_eq!(ts.unwrap(), 1709553600);
}

#[test]
fn parse_antigravity_reset_time_epoch() {
    let ts = parse_antigravity_reset_time("1709500800");
    assert_eq!(ts, Some(1709500800));
}

#[test]
fn parse_antigravity_error_code_rejects_nonzero() {
    let json = serde_json::json!({
        "code": 7,
        "userStatus": null,
    });
    assert!(parse_antigravity_user_status(&json).is_err());
}

#[test]
fn opencode_dedupe_prefers_message_id_across_db_and_legacy() {
    let ts = utc_dt(2026, 4, 1, 10, 0, 0);
    let base = UsageEvent {
        timestamp: ts,
        source: SourceKind::OpenCode,
        model: "gpt-5".to_string().into(),
        session: "s1".to_string().into(),
        project: Some("p1".to_string().into()),
        file_path: "opencode.db#msg_abc123".to_string().into(),
        usage: UsageAccumulator {
            input_tokens: 10,
            output_tokens: 5,
            ..UsageAccumulator::default()
        },
    };
    let mut events = vec![
        base.clone(),
        UsageEvent {
            file_path: "C:/Users/me/.local/share/opencode/storage/message/s1/msg_abc123.json"
                .to_string()
                .into(),
            ..base.clone()
        },
        UsageEvent {
            file_path: "opencode.db#msg_def456".to_string().into(),
            ..base.clone()
        },
        UsageEvent {
            source: SourceKind::Codex,
            ..base
        },
    ];

    dedupe_opencode_events(&mut events);
    assert_eq!(events.len(), 3);
    assert_eq!(
        events
            .iter()
            .filter(|e| e.source == SourceKind::OpenCode)
            .count(),
        2
    );
}

#[test]
fn opencode_dedupe_falls_back_to_signature_without_msg_id() {
    let ts = utc_dt(2026, 4, 1, 10, 0, 0);
    let base = UsageEvent {
        timestamp: ts,
        source: SourceKind::OpenCode,
        model: "gpt-5".to_string().into(),
        session: "s1".to_string().into(),
        project: Some("p1".to_string().into()),
        file_path: "unknown-a.json".to_string().into(),
        usage: UsageAccumulator {
            input_tokens: 10,
            output_tokens: 5,
            ..UsageAccumulator::default()
        },
    };
    let mut events = vec![
        base.clone(),
        UsageEvent {
            file_path: "unknown-b.json".to_string().into(),
            ..base.clone()
        },
        UsageEvent {
            usage: UsageAccumulator {
                input_tokens: 11,
                output_tokens: 5,
                ..UsageAccumulator::default()
            },
            ..base
        },
    ];

    dedupe_opencode_events(&mut events);
    assert_eq!(events.len(), 2);
}

#[test]
fn hydrate_cached_events_prefers_cached_metadata_over_file_fallback() {
    let ts = utc_dt(2026, 4, 10, 9, 30, 0);
    let file = DiscoveredFile {
        source: SourceKind::OpenCode,
        root: PathBuf::from("C:/Users/me/.local/share/opencode"),
        path: PathBuf::from("C:/Users/me/.local/share/opencode/storage/message/s1/msg_abc.json"),
    };
    let cached = CachedFileEntry {
        fingerprint: FileFingerprint {
            size: 100,
            modified_unix_secs: 1,
            modified_unix_nanos: 0,
        },
        stats: CachedFileStats::default(),
        events: vec![CachedUsageEvent {
            timestamp: ts,
            model: "gpt-5".to_string().into(),
            usage: UsageAccumulator {
                input_tokens: 12,
                output_tokens: 4,
                ..UsageAccumulator::default()
            },
            session: Some("cached-session".to_string().into()),
            project: Some("cached-project".to_string().into()),
            file_path: Some("opencode.db#msg_abc".to_string().into()),
            ..CachedUsageEvent::default()
        }],
        parsed_offset: 100,
        ..CachedFileEntry::default()
    };

    let stats = ParseStatsAtomic::default();
    let events = hydrate_cached_events(
        &file,
        &cached,
        DateFilter {
            since: None,
            until: None,
        },
        &TimeZoneMode::Utc,
        &crate::types::PricingTable::default_table(),
        &stats,
    );

    assert_eq!(events.len(), 1);
    let event = &events[0];
    assert_eq!(event.session, "cached-session".into());
    assert_eq!(event.project.as_deref(), Some("cached-project"));
    assert_eq!(event.file_path, "opencode.db#msg_abc".into());
}

#[test]
fn hydrate_cached_events_reprices_against_current_table() {
    let ts = utc_dt(2026, 4, 10, 9, 30, 0);
    let file = DiscoveredFile {
        source: SourceKind::Claude,
        root: PathBuf::from("C:/Users/me/.claude/projects"),
        path: PathBuf::from("C:/Users/me/.claude/projects/p/s.jsonl"),
    };
    let cached = CachedFileEntry {
        fingerprint: FileFingerprint {
            size: 100,
            modified_unix_secs: 1,
            modified_unix_nanos: 0,
        },
        stats: CachedFileStats::default(),
        events: vec![CachedUsageEvent {
            timestamp: ts,
            model: "claude-sonnet-4-6".to_string().into(),
            usage: UsageAccumulator {
                input_tokens: 1_000_000,
                cost_usd: 999.0, // stale cost from when the file was first parsed
                ..UsageAccumulator::default()
            },
            ..CachedUsageEvent::default()
        }],
        parsed_offset: 100,
        ..CachedFileEntry::default()
    };

    let stats = ParseStatsAtomic::default();
    let events = hydrate_cached_events(
        &file,
        &cached,
        DateFilter {
            since: None,
            until: None,
        },
        &TimeZoneMode::Utc,
        &crate::types::PricingTable::default_table(),
        &stats,
    );

    assert_eq!(events.len(), 1);
    // sonnet input is $3.0/Mtok -> 1M tokens = $3.00, replacing the stale $999.
    assert!(
        (events[0].usage.cost_usd - 3.0).abs() < 1e-6,
        "expected re-priced $3.00, got {}",
        events[0].usage.cost_usd
    );
}

#[test]
fn hydrate_reprices_unknown_model_to_zero_like_parser() {
    // Parser maps an unknown model to $0 (None => (0.0, true)); hydration must
    // match, NOT retain the stale cached cost, or cached vs fresh events drift.
    let ts = utc_dt(2026, 4, 10, 9, 30, 0);
    let file = DiscoveredFile {
        source: SourceKind::Claude,
        root: PathBuf::from("C:/Users/me/.claude/projects"),
        path: PathBuf::from("C:/Users/me/.claude/projects/p/s.jsonl"),
    };
    let cached = CachedFileEntry {
        fingerprint: FileFingerprint {
            size: 100,
            modified_unix_secs: 1,
            modified_unix_nanos: 0,
        },
        stats: CachedFileStats::default(),
        events: vec![CachedUsageEvent {
            timestamp: ts,
            model: "totally-unlisted-model-xyz".to_string().into(),
            usage: UsageAccumulator {
                input_tokens: 1_000_000,
                cost_usd: 42.0, // stale non-zero cost
                ..UsageAccumulator::default()
            },
            ..CachedUsageEvent::default()
        }],
        parsed_offset: 100,
        ..CachedFileEntry::default()
    };

    let stats = ParseStatsAtomic::default();
    let events = hydrate_cached_events(
        &file,
        &cached,
        DateFilter {
            since: None,
            until: None,
        },
        &TimeZoneMode::Utc,
        &crate::types::PricingTable::default_table(),
        &stats,
    );

    assert_eq!(events.len(), 1);
    assert_eq!(
        events[0].usage.cost_usd, 0.0,
        "unknown model must re-price to $0 to match the parser, not keep stale cost"
    );
}

#[test]
fn test_deepseek_parse() {
    let mock = r#"{
        "is_available": true,
        "balance_infos": [{"currency":"USD","total_balance":"24.50","granted_balance":"5.00","topped_up_balance":"19.50"}]
    }"#;
    let body: serde_json::Value = serde_json::from_str(mock).unwrap();
    let infos = body.get("balance_infos").and_then(|v| v.as_array());
    let first = infos.and_then(|arr| arr.first()).unwrap();
    let total = first
        .get("total_balance")
        .unwrap()
        .as_str()
        .unwrap()
        .parse::<f64>()
        .unwrap();
    assert!((total - 24.50).abs() < 0.001);
}

#[test]
fn test_openrouter_parse() {
    let mock = r#"{"data":{"label":"My Key","usage":1.50,"limit":10.00,"is_free_tier":false}}"#;
    let body: serde_json::Value = serde_json::from_str(mock).unwrap();
    let data = body.get("data").unwrap();
    let pct = data["usage"].as_f64().unwrap() / data["limit"].as_f64().unwrap() * 100.0;
    assert!((pct - 15.0).abs() < 0.001);
}

#[test]
fn test_parse_date_filter_formats() {
    assert_eq!(
        parse_date_filter(Some("2026-07-28")).unwrap(),
        Some(chrono::NaiveDate::from_ymd_opt(2026, 7, 28).unwrap())
    );
    assert_eq!(
        parse_date_filter(Some("20260728")).unwrap(),
        Some(chrono::NaiveDate::from_ymd_opt(2026, 7, 28).unwrap())
    );
    assert_eq!(
        parse_date_filter(Some("2026/07/28")).unwrap(),
        Some(chrono::NaiveDate::from_ymd_opt(2026, 7, 28).unwrap())
    );
    assert_eq!(
        parse_date_filter(Some("28/07/2026")).unwrap(),
        Some(chrono::NaiveDate::from_ymd_opt(2026, 7, 28).unwrap())
    );
    assert_eq!(
        parse_date_filter(Some("28-07-2026")).unwrap(),
        Some(chrono::NaiveDate::from_ymd_opt(2026, 7, 28).unwrap())
    );
    assert_eq!(
        parse_date_filter(Some("07/28/2026")).unwrap(),
        Some(chrono::NaiveDate::from_ymd_opt(2026, 7, 28).unwrap())
    );
    assert_eq!(parse_date_filter(None).unwrap(), None);
    assert!(parse_date_filter(Some("not-a-date")).is_err());
}

#[test]
fn test_parse_relative_dates() {
    use crate::pipeline::parse_relative_date;
    let today = chrono::NaiveDate::from_ymd_opt(2026, 8, 28).unwrap();

    assert_eq!(parse_relative_date("today", today), Some(today));
    assert_eq!(
        parse_relative_date("yesterday", today),
        Some(chrono::NaiveDate::from_ymd_opt(2026, 8, 27).unwrap())
    );
    assert_eq!(
        parse_relative_date("tomorrow", today),
        Some(chrono::NaiveDate::from_ymd_opt(2026, 8, 29).unwrap())
    );
    assert_eq!(
        parse_relative_date("1d", today),
        Some(chrono::NaiveDate::from_ymd_opt(2026, 8, 27).unwrap())
    );
    assert_eq!(
        parse_relative_date("7d", today),
        Some(chrono::NaiveDate::from_ymd_opt(2026, 8, 21).unwrap())
    );
    assert_eq!(
        parse_relative_date("30d", today),
        Some(chrono::NaiveDate::from_ymd_opt(2026, 7, 29).unwrap())
    );
    assert_eq!(
        parse_relative_date("30 days ago", today),
        Some(chrono::NaiveDate::from_ymd_opt(2026, 7, 29).unwrap())
    );
    assert_eq!(
        parse_relative_date("last 30 days", today),
        Some(chrono::NaiveDate::from_ymd_opt(2026, 7, 29).unwrap())
    );
    assert_eq!(
        parse_relative_date("past 30 days", today),
        Some(chrono::NaiveDate::from_ymd_opt(2026, 7, 29).unwrap())
    );
    assert_eq!(
        parse_relative_date("-30d", today),
        Some(chrono::NaiveDate::from_ymd_opt(2026, 7, 29).unwrap())
    );
    assert_eq!(
        parse_relative_date("1w", today),
        Some(chrono::NaiveDate::from_ymd_opt(2026, 8, 21).unwrap())
    );
    assert_eq!(
        parse_relative_date("2 weeks", today),
        Some(chrono::NaiveDate::from_ymd_opt(2026, 8, 14).unwrap())
    );
    assert_eq!(
        parse_relative_date("1m", today),
        Some(chrono::NaiveDate::from_ymd_opt(2026, 7, 28).unwrap())
    );
    assert_eq!(
        parse_relative_date("1 month ago", today),
        Some(chrono::NaiveDate::from_ymd_opt(2026, 7, 28).unwrap())
    );
    assert_eq!(
        parse_relative_date("1y", today),
        Some(chrono::NaiveDate::from_ymd_opt(2025, 8, 28).unwrap())
    );
    assert_eq!(
        parse_relative_date("this-month", today),
        Some(chrono::NaiveDate::from_ymd_opt(2026, 8, 1).unwrap())
    );
    assert_eq!(
        parse_relative_date("last-month", today),
        Some(chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap())
    );
    assert_eq!(
        parse_relative_date("this-year", today),
        Some(chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap())
    );
    assert_eq!(
        parse_relative_date("last-year", today),
        Some(chrono::NaiveDate::from_ymd_opt(2025, 1, 1).unwrap())
    );
    assert_eq!(parse_relative_date("invalid-text", today), None);
}

#[test]
fn test_parse_common_filter_validation() {
    let valid = crate::cli::CommonArgs {
        since: Some("2026-07-28".to_string()),
        until: Some("2026-08-28".to_string()),
        ..Default::default()
    };
    let filter = parse_common_filter(&valid).unwrap();
    assert_eq!(
        filter.since,
        Some(chrono::NaiveDate::from_ymd_opt(2026, 7, 28).unwrap())
    );
    assert_eq!(
        filter.until,
        Some(chrono::NaiveDate::from_ymd_opt(2026, 8, 28).unwrap())
    );

    let invalid = crate::cli::CommonArgs {
        since: Some("2026-08-28".to_string()),
        until: Some("2026-07-28".to_string()),
        ..Default::default()
    };
    assert!(parse_common_filter(&invalid).is_err());
}

#[test]
fn test_local_day_cache_matches_timezone_mode_across_dst_transitions() {
    use chrono::TimeZone as _;

    let zones = [
        TimeZoneMode::Utc,
        TimeZoneMode::Named(chrono_tz::Asia::Singapore),
        TimeZoneMode::Named(chrono_tz::America::New_York),
    ];

    // Check 48h windows around US spring-forward (2026-03-08) and fall-back (2026-11-01).
    let windows = [
        Utc.with_ymd_and_hms(2026, 3, 7, 12, 0, 0).unwrap(),
        Utc.with_ymd_and_hms(2026, 10, 31, 12, 0, 0).unwrap(),
    ];

    for tz in &zones {
        let mut cache = LocalDayCache::new(tz);
        for &start in &windows {
            for step in 0..(48 * 4) {
                let ts = start + chrono::TimeDelta::minutes(step * 15);
                assert_eq!(
                    cache.date_of(ts),
                    tz.date_of(ts),
                    "mismatch at {ts} for {tz:?}"
                );
            }
            // Also sweep backward to verify cache invalidation across backward jumps.
            for step in (0..(48 * 4)).rev() {
                let ts = start + chrono::TimeDelta::minutes(step * 15);
                assert_eq!(
                    cache.date_of(ts),
                    tz.date_of(ts),
                    "reverse mismatch at {ts} for {tz:?}"
                );
            }
        }
    }
}

#[test]
fn test_pricing_cache_binary_roundtrip_and_json_upgrade() {
    use crate::types::{ContextTierRate, PricingRate, TokenRates};

    let tmp_dir = std::env::temp_dir().join(format!("tu-pricing-bin-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp_dir);
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let cache_path = tmp_dir.join("pricing-test.cache");

    let mut exact = std::collections::HashMap::new();
    let tier_std = TokenRates {
        input_per_million: 4.0,
        output_per_million: 15.0,
        cache_creation_per_million: 5.0,
        cache_creation_1h_per_million: 8.0,
        cache_read_per_million: 0.4,
        reasoning_output_per_million: 12.0,
    };
    exact.insert(
        "synthetic-model".to_string(),
        PricingRate {
            input_per_million: 2.0,
            output_per_million: 10.0,
            cache_creation_per_million: 2.5,
            cache_creation_1h_per_million: Some(4.0),
            cache_read_per_million: 0.2,
            reasoning_output_per_million: 0.0,
            fast: Some(Box::new(TokenRates {
                input_per_million: 4.0,
                output_per_million: 20.0,
                cache_creation_per_million: 5.0,
                cache_creation_1h_per_million: 8.0,
                cache_read_per_million: 0.4,
                reasoning_output_per_million: 0.0,
            })),
            ultrafast: Some(Box::new(TokenRates {
                input_per_million: 12.0,
                output_per_million: 60.0,
                cache_creation_per_million: 15.0,
                cache_creation_1h_per_million: 24.0,
                cache_read_per_million: 1.2,
                reasoning_output_per_million: 0.0,
            })),
            context_tiers: vec![ContextTierRate {
                threshold_tokens: 272_000,
                standard: tier_std,
                fast: Some(tier_std),
                ultrafast: None,
            }],
            ..PricingRate::default()
        },
    );

    crate::pipeline::pricing::save_pricing_cache(&cache_path, 1, 1_795_000_000, &exact);
    let raw = std::fs::read(&cache_path).unwrap();
    assert!(raw.starts_with(b"TUP1"));

    let loaded = crate::pipeline::pricing::load_pricing_cache(&cache_path, 1).unwrap();
    assert_eq!(loaded.fetched_unix, 1_795_000_000);
    let rate = loaded.exact.get("synthetic-model").unwrap();
    assert_eq!(
        serde_json::to_value(rate).unwrap(),
        serde_json::to_value(exact.get("synthetic-model").unwrap()).unwrap()
    );

    // Legacy JSON cache loads cleanly and upgrades to TUP1 binary on disk.
    let legacy_path = tmp_dir.join("legacy-json.cache");
    let json_bytes = serde_json::to_vec(&loaded).unwrap();
    std::fs::write(&legacy_path, json_bytes).unwrap();
    let upgraded = crate::pipeline::pricing::load_pricing_cache(&legacy_path, 1).unwrap();
    assert_eq!(upgraded.exact.len(), 1);
    assert!(std::fs::read(&legacy_path).unwrap().starts_with(b"TUP1"));

    let _ = std::fs::remove_dir_all(&tmp_dir);
}
