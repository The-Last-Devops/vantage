//! Background scheduler + one-shot probing + heartbeat/debug persistence.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::Value;
use sqlx::types::Json;
use uuid::Uuid;

use super::checks::probe;
use super::{cfg_bool, cfg_u64, messages, Beat, Monitor, PushInfo, TICK};
use crate::AppState;

pub fn spawn(state: AppState) {
    tokio::spawn(async move {
        let mut last_run: HashMap<Uuid, Instant> = HashMap::new();
        let streaks: Arc<Mutex<HashMap<Uuid, u64>>> = Arc::new(Mutex::new(HashMap::new()));
        // Push monitors: when we last wrote a "stale" beat (one per interval, no spam),
        // and which ones already had their pre-3.14.2 last push recovered from heartbeats.
        let mut stale_written: HashMap<Uuid, chrono::DateTime<chrono::Utc>> = HashMap::new();
        let mut backfilled: std::collections::HashSet<Uuid> = std::collections::HashSet::new();

        loop {
            match load_monitors(&state).await {
                Ok(monitors) => {
                    let now = Instant::now();
                    let live: std::collections::HashSet<Uuid> =
                        monitors.iter().map(|m| m.id).collect();
                    last_run.retain(|id, _| live.contains(id));
                    stale_written.retain(|id, _| live.contains(id));
                    streaks.lock().unwrap().retain(|id, _| live.contains(id));

                    for mut m in monitors {
                        // Push monitors are judged every tick from the row we just loaded
                        // (no extra query), so a missed push is noticed within seconds of
                        // the interval running out, not up to a whole interval later.
                        if let Some(p) = m.push.as_mut() {
                            if p.last.is_none() && backfilled.insert(m.id) {
                                p.last = backfill_last_push(&state, m.id).await;
                            }
                            if let Some(msg) = push_stale_message(
                                p,
                                m.interval,
                                stale_written.get(&m.id).copied(),
                                chrono::Utc::now(),
                            ) {
                                stale_written.insert(m.id, chrono::Utc::now());
                                let data = state.data.clone();
                                let id = m.id;
                                tokio::spawn(async move {
                                    let beat = Beat {
                                        up: false,
                                        latency_ms: None,
                                        status_code: None,
                                        message: Some(msg),
                                        debug: None,
                                    };
                                    if let Err(e) = write_beat(&data, id, &beat).await {
                                        tracing::error!(error = %e, monitor = %id, "write heartbeat");
                                    }
                                });
                            }
                            continue;
                        }
                        let due = match last_run.get(&m.id) {
                            Some(t) => now.duration_since(*t) >= m.interval,
                            None => true,
                        };
                        if due {
                            last_run.insert(m.id, now);
                            let data = state.data.clone();
                            let config = state.config.clone();
                            let streaks = streaks.clone();
                            tokio::spawn(async move {
                                let mut beat = probe(&m).await;
                                // The raw check result (before upside-down / retries) is what
                                // we classify the debug record by.
                                let raw_up = beat.up;
                                let debug = beat.debug.take();

                                if cfg_bool(&m.config, "upside_down") {
                                    beat.up = !beat.up;
                                    if !beat.up {
                                        beat.message = Some("up (inverted by upside-down)".into());
                                    }
                                }
                                let retries = cfg_u64(&m.config, "retries", 1);
                                let streak = {
                                    let mut g = streaks.lock().unwrap();
                                    let s = if beat.up {
                                        0
                                    } else {
                                        g.get(&m.id).copied().unwrap_or(0) + 1
                                    };
                                    g.insert(m.id, s);
                                    s
                                };
                                if !beat.up && streak <= retries {
                                    beat.up = true;
                                    beat.message = Some(format!(
                                        "{} (retry {}/{})",
                                        beat.message.as_deref().unwrap_or("check failed"),
                                        streak,
                                        retries
                                    ));
                                }
                                if let Err(e) = write_beat(&data, m.id, &beat).await {
                                    tracing::error!(error = %e, monitor = %m.id, "write heartbeat");
                                }
                                if let Some(detail) = debug {
                                    let outcome = if raw_up { "ok" } else { "err" };
                                    let _ = write_debug(&config, m.id, outcome, &detail).await;
                                }
                            });
                        }
                    }
                }
                Err(e) => tracing::error!(error = %e, "load monitors"),
            }
            tokio::time::sleep(TICK).await;
        }
    });
}

/// Probe a monitor once, immediately — called right after a monitor is created so
/// its status (and any alert on it) doesn't wait for the next scheduler cycle.
/// Records the raw result (no retry grace) so a service that's already down shows
/// down at once. Push monitors have nothing to probe and are skipped.
pub async fn check_once(state: &AppState, monitor_id: Uuid) {
    let row: Option<(String, String, i32, Json<Value>)> = sqlx::query_as(
        "SELECT kind::text, target, interval_secs, config FROM monitors \
         WHERE id = $1 AND enabled = true",
    )
    .bind(monitor_id)
    .fetch_optional(&state.config)
    .await
    .unwrap_or(None);
    let Some((kind, target, interval_secs, config)) = row else {
        return;
    };
    if kind == "push" {
        return;
    }
    let m = Monitor {
        id: monitor_id,
        kind,
        target,
        interval: Duration::from_secs(interval_secs.max(1) as u64),
        config: config.0,
        push: None,
    };
    let mut beat = probe(&m).await;
    let raw_up = beat.up;
    let debug = beat.debug.take();
    if cfg_bool(&m.config, "upside_down") {
        beat.up = !beat.up;
        if !beat.up {
            beat.message = Some("up (inverted by upside-down)".into());
        }
    }
    if let Err(e) = write_beat(&state.data, m.id, &beat).await {
        tracing::error!(error = %e, monitor = %m.id, "check_once write heartbeat");
    }
    if let Some(detail) = debug {
        let _ = write_debug(
            &state.config,
            m.id,
            if raw_up { "ok" } else { "err" },
            &detail,
        )
        .await;
    }
}

async fn load_monitors(state: &AppState) -> anyhow::Result<Vec<Monitor>> {
    type Row = (
        Uuid,
        String,
        String,
        i32,
        Json<Value>,
        chrono::DateTime<chrono::Utc>,
        Option<chrono::DateTime<chrono::Utc>>,
        Option<String>,
    );
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT id, kind::text, target, interval_secs, config, created_at, \
                last_push_at, last_push_msg \
         FROM monitors WHERE enabled = true",
    )
    .fetch_all(&state.config)
    .await?;
    Ok(rows
        .into_iter()
        .map(
            |(id, kind, target, interval_secs, config, created_at, last_at, last_msg)| {
                let push = (kind == "push").then(|| PushInfo {
                    created_at,
                    last: last_at.map(|t| (t, last_msg)),
                });
                Monitor {
                    id,
                    kind,
                    target,
                    interval: Duration::from_secs(interval_secs.max(1) as u64),
                    config: config.0,
                    push,
                }
            },
        )
        .collect())
}

async fn write_beat(data: &sqlx::PgPool, monitor_id: Uuid, beat: &Beat) -> anyhow::Result<()> {
    sqlx::query(
        "INSERT INTO heartbeats (time, monitor_id, up, latency_ms, status_code, message) \
         VALUES (now(), $1, $2, $3, $4, $5)",
    )
    .bind(monitor_id)
    .bind(beat.up)
    .bind(beat.latency_ms)
    .bind(beat.status_code)
    .bind(beat.message.as_deref())
    .execute(data)
    .await?;
    Ok(())
}

/// Upsert the last 'ok' / 'err' request-response detail for a monitor.
async fn write_debug(
    config: &sqlx::PgPool,
    monitor_id: Uuid,
    outcome: &str,
    detail: &Value,
) -> anyhow::Result<()> {
    sqlx::query(
        "INSERT INTO monitor_debug (monitor_id, outcome, detail, at) VALUES ($1, $2, $3, now()) \
         ON CONFLICT (monitor_id, outcome) DO UPDATE SET detail = EXCLUDED.detail, at = now()",
    )
    .bind(monitor_id)
    .bind(outcome)
    .bind(sqlx::types::Json(detail))
    .execute(config)
    .await?;
    Ok(())
}

/// The "down" message a push monitor needs right now, or None (fresh, pending, or a
/// stale beat for this outage was already written within the last interval).
///
/// - pushed before, last push older than the interval → "no push for 17m (last …)";
/// - never pushed → pending for max(2 × interval, 24 h) after creation (a new monitor
///   whose job isn't wired up yet is not an outage), then "never pushed since created …"
///   — a job that never managed to push (wrong token, broken CronJob) must still alert.
fn push_stale_message(
    p: &PushInfo,
    interval: Duration,
    last_written: Option<chrono::DateTime<chrono::Utc>>,
    now: chrono::DateTime<chrono::Utc>,
) -> Option<String> {
    let iv = chrono::Duration::seconds(interval.as_secs() as i64);
    let msg = match &p.last {
        Some((t, msg)) => {
            if now - *t <= iv {
                return None;
            }
            // A push after our last stale beat starts a new outage: report at once.
            if last_written.is_some_and(|w| w > *t && now - w < iv) {
                return None;
            }
            messages::push_stale(*t, msg.as_deref(), now)
        }
        None => {
            let grace = (iv * 2).max(chrono::Duration::hours(24));
            if now - p.created_at <= grace || last_written.is_some_and(|w| now - w < iv) {
                return None;
            }
            messages::never_pushed(p.created_at)
        }
    };
    Some(msg)
}

/// Monitors created before `last_push_at` existed: recover the last push once from
/// heartbeats and persist it, so they aren't judged "never pushed" after an upgrade.
/// Only this one-time recovery tells pushes from the scheduler's own beats by message
/// text; from then on the push endpoint records every push on the monitor row.
async fn backfill_last_push(
    state: &AppState,
    id: Uuid,
) -> Option<(chrono::DateTime<chrono::Utc>, Option<String>)> {
    let last: Option<(chrono::DateTime<chrono::Utc>, Option<String>)> = sqlx::query_as(
        "SELECT time, message FROM heartbeats WHERE monitor_id = $1 \
         AND (message IS NULL OR (message NOT LIKE 'no push%' AND message NOT LIKE 'never pushed%')) \
         ORDER BY time DESC LIMIT 1",
    )
    .bind(id)
    .fetch_optional(&state.data)
    .await
    .ok()
    .flatten();
    if let Some((t, msg)) = &last {
        let _ = sqlx::query(
            "UPDATE monitors SET last_push_at = $2, last_push_msg = $3 \
             WHERE id = $1 AND last_push_at IS NULL",
        )
        .bind(id)
        .bind(t)
        .bind(msg)
        .execute(&state.config)
        .await;
    }
    last
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};

    fn at(min: i64) -> chrono::DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 3, 12, 0, 0).unwrap() + chrono::Duration::minutes(min)
    }
    const IV: Duration = Duration::from_secs(900);

    #[test]
    fn stale_push_reported_once_per_interval() {
        let p = PushInfo {
            created_at: at(-10_000),
            last: Some((at(0), Some("ok".into()))),
        };
        assert!(push_stale_message(&p, IV, None, at(15)).is_none()); // exactly on time
        let m = push_stale_message(&p, IV, None, at(16)).unwrap();
        assert!(m.starts_with("no push for 16m"), "{m}");
        assert!(push_stale_message(&p, IV, Some(at(16)), at(20)).is_none()); // no spam
        assert!(push_stale_message(&p, IV, Some(at(16)), at(31)).is_some()); // next interval
    }

    #[test]
    fn push_after_stale_beat_starts_a_new_outage() {
        // Stale beat written at 16, then a push at 20, then silence: alert at 35+.
        let p = PushInfo {
            created_at: at(-10_000),
            last: Some((at(20), None)),
        };
        assert!(push_stale_message(&p, IV, Some(at(16)), at(36)).is_some());
    }

    #[test]
    fn never_pushed_is_pending_then_down() {
        let p = PushInfo {
            created_at: at(0),
            last: None,
        };
        assert!(push_stale_message(&p, IV, None, at(60)).is_none()); // pending
        assert!(push_stale_message(&p, IV, None, at(24 * 60)).is_none()); // grace = 24h
        let m = push_stale_message(&p, IV, None, at(24 * 60 + 1)).unwrap();
        assert_eq!(m, "never pushed since created 03/12 12:00 UTC");
        assert!(push_stale_message(&p, IV, Some(at(24 * 60 + 1)), at(24 * 60 + 5)).is_none());
        // Long interval: grace is 2 × interval.
        let long = Duration::from_secs(86_400);
        assert!(push_stale_message(&p, long, None, at(47 * 60)).is_none());
        assert!(push_stale_message(&p, long, None, at(48 * 60 + 1)).is_some());
    }
}
