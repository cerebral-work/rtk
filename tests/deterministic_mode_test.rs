//! Binary-level verification of `RTK_DETERMINISTIC=1` (estate TOD-285..291).
//!
//! Spawns the compiled `rtk` binary with isolated `HOME` / `RTK_DB_PATH` so
//! env-var behavior is verified end-to-end without mutating process env in
//! parallel unit tests.

use std::path::Path;

mod common;

fn seed_db(db_path: &Path, exec_time_ms: i64) {
    let conn = rusqlite::Connection::open(db_path).expect("open sqlite db");
    conn.execute_batch(
        "CREATE TABLE commands (
            id INTEGER PRIMARY KEY,
            timestamp TEXT NOT NULL,
            original_cmd TEXT NOT NULL,
            rtk_cmd TEXT NOT NULL,
            input_tokens INTEGER NOT NULL,
            output_tokens INTEGER NOT NULL,
            saved_tokens INTEGER NOT NULL,
            savings_pct REAL NOT NULL,
            exec_time_ms INTEGER DEFAULT 0,
            project_path TEXT DEFAULT ''
        );",
    )
    .expect("create commands table");

    let ts = chrono::Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO commands (
            timestamp, original_cmd, rtk_cmd, input_tokens, output_tokens,
            saved_tokens, savings_pct, exec_time_ms, project_path
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        rusqlite::params![
            ts,
            "git status",
            "rtk git status",
            1000_i64,
            200_i64,
            800_i64,
            80.0_f64,
            exec_time_ms,
            "/tmp/project"
        ],
    )
    .expect("insert sample command");
}

fn run_gain(home: &Path, db_path: &Path, args: &[&str], deterministic: bool) -> (String, String) {
    let mut cmd = common::rtk_command();
    cmd.args(args)
        .env("HOME", home)
        .env("RTK_DB_PATH", db_path)
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .env("XDG_DATA_HOME", home.join(".local").join("share"));
    if deterministic {
        cmd.env("RTK_DETERMINISTIC", "1");
    } else {
        cmd.env_remove("RTK_DETERMINISTIC");
    }
    let out = cmd.output().expect("run rtk gain");
    assert!(
        out.status.success(),
        "rtk {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&out.stderr)
    );
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn gain_daily_period_table_is_byte_identical_under_rtk_deterministic() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let home = tmp.path().join("home");
    std::fs::create_dir_all(&home).expect("mkdir home");

    let db_fast = tmp.path().join("fast.db");
    let db_slow = tmp.path().join("slow.db");
    seed_db(&db_fast, 120);
    seed_db(&db_slow, 9_400);

    let (det_fast, _) = run_gain(&home, &db_fast, &["gain", "--daily"], true);
    let (det_slow, _) = run_gain(&home, &db_slow, &["gain", "--daily"], true);
    assert_eq!(
        det_fast, det_slow,
        "RTK_DETERMINISTIC=1 must make `rtk gain --daily` byte-identical across differing exec times"
    );
    assert!(!det_fast.contains("120ms"));
    assert!(!det_fast.contains("9.4s"));
    assert!(det_fast.contains("TOTAL"));

    let (norm_fast, _) = run_gain(&home, &db_fast, &["gain", "--daily"], false);
    let (norm_slow, _) = run_gain(&home, &db_slow, &["gain", "--daily"], false);
    assert_ne!(norm_fast, norm_slow);
    assert!(norm_fast.contains("120ms"));
    assert!(norm_slow.contains("9.4s"));
}

#[test]
fn gain_summary_is_byte_identical_across_exec_times_and_widths_under_rtk_deterministic() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let home = tmp.path().join("home");
    std::fs::create_dir_all(home.join(".claude")).expect("mkdir .claude");

    let db_fast = tmp.path().join("fast.db");
    let db_huge = tmp.path().join("huge.db");
    seed_db(&db_fast, 50);
    // 1000m0s is 7 chars (> default time_width 6); exercises the fixed width in deterministic mode.
    seed_db(&db_huge, 60_000_000);

    let (det_fast, err_fast) = run_gain(&home, &db_fast, &["gain"], true);
    let (det_huge, err_huge) = run_gain(&home, &db_huge, &["gain"], true);
    assert_eq!(det_fast, det_huge);
    assert_eq!(err_fast, err_huge);
    assert!(!det_fast.contains("Total exec time"));
    assert!(!det_fast.contains('\x1b'));
    assert!(
        err_fast.is_empty(),
        "hook warnings must be suppressed: {err_fast}"
    );

    let (norm_fast, _) = run_gain(&home, &db_fast, &["gain"], false);
    let (norm_huge, _) = run_gain(&home, &db_huge, &["gain"], false);
    assert_ne!(norm_fast, norm_huge);
    assert!(norm_fast.contains("Total exec time"));
}
