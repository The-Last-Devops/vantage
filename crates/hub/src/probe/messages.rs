//! Human-readable failure messages for heartbeats. These end up verbatim in alert
//! notifications (Discord etc.), so each one must say *why* a check failed without
//! anyone having to open the hub.

/// Cap on a heartbeat message (what an alert shows).
pub(super) const MSG_CAP: usize = 200;
/// Cap on the response-body excerpt appended to "unexpected status".
const EXCERPT_CAP: usize = 150;

/// `[kind host:port] plain-language cause` for a failed HTTP request, written for
/// the person reading the alert: no URL (the monitor names it), no library jargon
/// ("error sending request", "client error (Connect)"), concrete facts instead
/// (which host:port, how long we waited, when the certificate expired).
pub(super) fn describe_reqwest_error(e: reqwest::Error, timeout_secs: u64, target: &str) -> String {
    let e = e.without_url();
    let mut parts: Vec<String> = Vec::new();
    let mut cur: Option<&(dyn std::error::Error + 'static)> = Some(&e);
    while let Some(err) = cur {
        let s = err.to_string();
        // hyper/reqwest often repeat the inner message in the outer one.
        if !s.is_empty() && !parts.last().is_some_and(|p| p == &s || p.ends_with(&s)) {
            parts.push(s);
        }
        cur = err.source();
    }
    let lc = parts.join(" | ").to_ascii_lowercase();
    let at = host_port(target);
    let (kind, human) = if e.is_timeout() || lc.contains("timed out") {
        (
            "timeout",
            Some(format!("no response from {at} within {timeout_secs}s")),
        )
    } else if let Some(h) = human_dns(&lc) {
        ("DNS", Some(h))
    } else if lc.contains("certificate") || lc.contains("tls") || lc.contains("handshake") {
        ("TLS", human_tls(&lc))
    } else if e.is_connect() {
        ("connect", human_connect(&lc))
    } else if e.is_redirect() {
        ("redirect", None)
    } else if e.is_body() || e.is_decode() {
        (
            "body",
            Some("connection dropped while reading the response".into()),
        )
    } else {
        ("request", None)
    };
    let label = if kind == "timeout" {
        format!("[timeout {timeout_secs}s]")
    } else {
        format!("[{kind} {at}]")
    };
    match human {
        Some(h) => fit(&label, vec![h]),
        None => {
            // Unknown shape: show the real chain minus the generic wrapper layers.
            let useful: Vec<String> = parts.into_iter().filter(|p| !is_noise(p)).collect();
            fit(
                &label,
                if useful.is_empty() {
                    vec!["request failed".into()]
                } else {
                    useful
                },
            )
        }
    }
}

/// Wrapper messages from reqwest/hyper that say nothing about the cause.
fn is_noise(p: &str) -> bool {
    let p = p.to_ascii_lowercase();
    p == "error sending request"
        || p.starts_with("client error (")
        || p == "tcp connect error"
        || p == "error trying to connect"
}

/// "host:port" of a URL (or the input as-is when it isn't one).
fn host_port(target: &str) -> String {
    reqwest::Url::parse(target)
        .ok()
        .and_then(|u| {
            let h = u.host_str()?.to_owned();
            Some(format!("{h}:{}", u.port_or_known_default()?))
        })
        .unwrap_or_else(|| target.to_owned())
}

fn human_connect(lc: &str) -> Option<String> {
    let s = if lc.contains("refused") {
        "connection refused — nothing is listening on that port (service down?)"
    } else if lc.contains("reset") {
        "connection reset by the server"
    } else if lc.contains("no route to host") {
        "no route to host — network or firewall blocks it"
    } else if lc.contains("network is unreachable") || lc.contains("unreachable") {
        "network unreachable from the hub"
    } else if lc.contains("closed") || lc.contains("eof") {
        "server closed the connection before answering"
    } else {
        return None;
    };
    Some(s.into())
}

fn human_dns(lc: &str) -> Option<String> {
    if lc.contains("temporary failure") || lc.contains("try again") {
        Some(
            "DNS server did not answer (temporary failure) — resolver problem, not the site".into(),
        )
    } else if lc.contains("nodename nor servname")
        || lc.contains("name or service not known")
        || lc.contains("no address associated")
        || lc.contains("nxdomain")
        || lc.contains("no such host")
        || lc.contains("did not resolve")
        || lc.contains("dns error")
        || lc.contains("failed to lookup")
    {
        Some("domain not found (no A/AAAA record — typo, expired or deleted domain?)".into())
    } else {
        None
    }
}

fn human_tls(lc: &str) -> Option<String> {
    if lc.contains("expired") {
        // rustls: "… certificate is not valid after 1428883199 (…)"
        let when = lc
            .split("not valid after ")
            .nth(1)
            .and_then(|r| r.split(|c: char| !c.is_ascii_digit()).next())
            .and_then(|n| n.parse::<i64>().ok())
            .and_then(|ts| chrono::DateTime::from_timestamp(ts, 0));
        return Some(match when {
            Some(t) => format!(
                "certificate expired on {} ({} ago)",
                t.format("%Y-%m-%d %H:%M UTC"),
                fmt_age((chrono::Utc::now() - t).num_seconds())
            ),
            None => "certificate expired".into(),
        });
    }
    let s = if lc.contains("notvalidforname") || lc.contains("not valid for name") {
        "certificate does not cover this hostname"
    } else if lc.contains("unknownissuer") || lc.contains("unknown issuer") {
        "certificate from an unknown CA (self-signed, or missing intermediate cert)"
    } else if lc.contains("notvalidyet") || lc.contains("not valid before") {
        "certificate not valid yet (issued in the future? check clocks)"
    } else if lc.contains("revoked") {
        "certificate revoked"
    } else if lc.contains("close_notify") || lc.contains("unexpected eof") {
        "server dropped the connection during the TLS handshake (overloaded or blocking us?)"
    } else {
        return None;
    };
    Some(s.into())
}

/// Label + parts joined by ": ", dropping leading parts until it fits the cap.
fn fit(label: &str, mut parts: Vec<String>) -> String {
    loop {
        let s = format!("{label} {}", parts.join(": "));
        if s.chars().count() <= MSG_CAP || parts.len() <= 1 {
            return s.chars().take(MSG_CAP).collect();
        }
        parts.remove(0);
    }
}

/// Reword the SSRF guard's errors: a failed lookup is a DNS problem, the rest
/// (blocked internal address, bad URL) are stated as-is.
pub(super) fn describe_guard_error(msg: &str) -> String {
    let lc = msg.to_ascii_lowercase();
    let s = if lc.starts_with("cannot resolve") || lc.contains("did not resolve") {
        // "cannot resolve <host>: <os text>"
        let host = msg
            .strip_prefix("cannot resolve ")
            .and_then(|r| r.split(':').next())
            .or_else(|| msg.split_whitespace().next())
            .unwrap_or("");
        let why = human_dns(&lc).unwrap_or_else(|| msg.to_owned());
        format!("[DNS {host}] {why}")
    } else {
        msg.to_owned()
    };
    s.chars().take(MSG_CAP).collect()
}

/// Who actually answered: the `Server` header plus a CDN request id (Cloudflare
/// `cf-ray`) — tells the CDN's own error page apart from the origin's.
pub(super) fn responder(headers: &serde_json::Map<String, serde_json::Value>) -> Option<String> {
    let get = |k: &str| {
        headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(k))
            .and_then(|(_, v)| v.as_str())
            .filter(|v| !v.is_empty())
    };
    match (get("server"), get("cf-ray")) {
        (Some(s), Some(r)) => Some(format!("from {s}, ray {r}")),
        (Some(s), None) => Some(format!("from {s}")),
        (None, Some(r)) => Some(format!("ray {r}")),
        _ => None,
    }
}

/// "unexpected status 502 Bad Gateway (from cloudflare, ray …): <body text>".
pub(super) fn unexpected_status(code: u16, via: Option<&str>, body: &str) -> String {
    let reason = reqwest::StatusCode::from_u16(code)
        .ok()
        .and_then(|c| c.canonical_reason())
        .map(|r| format!(" {r}"))
        .unwrap_or_default();
    let via = via.map(|v| format!(" ({v})")).unwrap_or_default();
    let ex = body_excerpt(body);
    let tail = if ex.is_empty() {
        ": empty body".to_owned()
    } else {
        format!(": {ex}")
    };
    let s = format!("unexpected status {code}{reason}{via}{tail}");
    s.chars().take(MSG_CAP).collect()
}

/// First ~150 chars of the body's visible text: HTML tags, `<script>`/`<style>`
/// contents and runs of whitespace removed, common entities decoded.
pub(super) fn body_excerpt(body: &str) -> String {
    let mut text = String::with_capacity(body.len().min(8192));
    let lc = body.to_ascii_lowercase();
    let mut i = 0;
    let bytes = body.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b'<' {
            // Skip the whole element body for script/style, else just the tag.
            let skip_to = ["script", "style"].iter().find_map(|t| {
                lc[i + 1..].starts_with(t).then(|| {
                    let close = format!("</{t}");
                    lc[i..].find(&close).map(|p| i + p + close.len())
                })?
            });
            let from = skip_to.unwrap_or(i);
            match lc[from..].find('>') {
                Some(p) => i = from + p + 1,
                None => break,
            }
            text.push(' ');
        } else {
            let next = body[i..].find('<').map_or(body.len(), |p| i + p);
            text.push_str(&body[i..next]);
            i = next;
        }
        if text.len() > 4 * EXCERPT_CAP {
            break;
        }
    }
    let text = text
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'");
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.chars().count() > EXCERPT_CAP {
        let mut s: String = collapsed.chars().take(EXCERPT_CAP - 1).collect();
        s.push('…');
        s
    } else {
        collapsed
    }
}

/// "17m", "2h5m", "3d" — compact age for alert text.
pub(super) fn fmt_age(secs: i64) -> String {
    let s = secs.max(0);
    match s {
        0..=59 => format!("{s}s"),
        60..=3599 => format!("{}m", s / 60),
        3600..=172_799 => match (s % 3600) / 60 {
            0 => format!("{}h", s / 3600),
            m => format!("{}h{m}m", s / 3600),
        },
        _ => format!("{}d", s / 86_400),
    }
}

/// "no push for 17m (last 15:52 UTC: syncing=21 boot=0 …)".
pub(super) fn push_stale(
    last: chrono::DateTime<chrono::Utc>,
    last_msg: Option<&str>,
    now: chrono::DateTime<chrono::Utc>,
) -> String {
    let age = fmt_age((now - last).num_seconds());
    let when = if (now - last).num_hours() >= 24 {
        last.format("%d/%m %H:%M UTC").to_string()
    } else {
        last.format("%H:%M UTC").to_string()
    };
    let s = match last_msg.map(str::trim).filter(|m| !m.is_empty()) {
        Some(m) => format!("no push for {age} (last {when}: {m})"),
        None => format!("no push for {age} (last {when})"),
    };
    if s.chars().count() > MSG_CAP {
        let mut t: String = s.chars().take(MSG_CAP - 2).collect();
        t.push_str("…)");
        t
    } else {
        s
    }
}

/// `base + extra` when that fits the message cap, else `base` unchanged.
pub(super) fn append_if_fits(base: String, extra: &str) -> String {
    if base.chars().count() + extra.chars().count() <= MSG_CAP {
        base + extra
    } else {
        base
    }
}

/// "never pushed since created 03/12 09:50 UTC".
pub(super) fn never_pushed(created: chrono::DateTime<chrono::Utc>) -> String {
    format!(
        "never pushed since created {}",
        created.format("%d/%m %H:%M UTC")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excerpt_strips_tags_scripts_and_whitespace() {
        let html = "<html><head><title>502: Bad gateway</title><style>body{color:red}</style>\
                    <script>var x = '<b>';</script></head><body>\n\n  <h1>Bad   Gateway</h1>\
                    <p>cloudflare&nbsp;Ray ID: abc</p></body></html>";
        assert_eq!(
            body_excerpt(html),
            "502: Bad gateway Bad Gateway cloudflare Ray ID: abc"
        );
        assert_eq!(body_excerpt("plain text  body"), "plain text body");
        assert_eq!(body_excerpt(""), "");
        assert!(body_excerpt(&"x ".repeat(500)).chars().count() <= EXCERPT_CAP);
        // Unterminated tag must not panic.
        assert_eq!(body_excerpt("oops <b"), "oops");
    }

    #[test]
    fn status_message() {
        assert_eq!(
            unexpected_status(502, None, ""),
            "unexpected status 502 Bad Gateway: empty body"
        );
        assert_eq!(
            unexpected_status(
                502,
                Some("from cloudflare, ray 8f1"),
                "<h1>origin down</h1>"
            ),
            "unexpected status 502 Bad Gateway (from cloudflare, ray 8f1): origin down"
        );
    }

    #[test]
    fn fit_drops_outer_layers_first() {
        let parts = vec![
            "error sending request".to_string(),
            "x".repeat(190),
            "Connection refused (os error 111)".to_string(),
        ];
        let s = fit("[connect]", parts);
        assert!(s.chars().count() <= MSG_CAP);
        assert!(s.ends_with("Connection refused (os error 111)"));
    }

    #[test]
    fn guard_dns() {
        assert_eq!(
            describe_guard_error("cannot resolve x.invalid: failed to lookup address information: Name or service not known"),
            "[DNS x.invalid] domain not found (no A/AAAA record — typo, expired or deleted domain?)"
        );
    }

    #[test]
    fn tls_expiry_is_a_date() {
        let s = human_tls("invalid peer certificate: certificate expired: verification time 1796290613 (unix), but certificate is not valid after 1428883199 (367407414 seconds ago)").unwrap();
        assert!(s.starts_with("certificate expired on 2015-04-12"), "{s}");
    }

    #[test]
    fn ages() {
        assert_eq!(fmt_age(42), "42s");
        assert_eq!(fmt_age(17 * 60 + 5), "17m");
        assert_eq!(fmt_age(2 * 3600 + 5 * 60), "2h5m");
        assert_eq!(fmt_age(3 * 86_400), "3d");
    }

    #[test]
    fn push_stale_text() {
        use chrono::TimeZone;
        let last = chrono::Utc
            .with_ymd_and_hms(2026, 12, 3, 15, 52, 0)
            .unwrap();
        let now = last + chrono::Duration::minutes(17);
        assert_eq!(
            push_stale(last, Some("syncing=21 boot=0"), now),
            "no push for 17m (last 15:52 UTC: syncing=21 boot=0)"
        );
        assert_eq!(
            push_stale(last, None, now),
            "no push for 17m (last 15:52 UTC)"
        );
    }

    #[tokio::test]
    async fn real_errors_are_labelled() {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(5))
            .build()
            .unwrap();
        // Closed port on loopback → connection refused.
        let e = client.get("http://127.0.0.1:9/").send().await.unwrap_err();
        let s = describe_reqwest_error(e, 5, "http://127.0.0.1:9/");
        assert!(
            s.starts_with("[connect 127.0.0.1:9] connection refused"),
            "{s}"
        );
    }
}
