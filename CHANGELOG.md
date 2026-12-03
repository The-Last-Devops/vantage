# Changelog

All notable changes to **Vantage** are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Each released version's section is used verbatim as the GitHub Release notes
(extracted by `.github/workflows/release.yml`), so keep entries user-facing.

## [Unreleased]

### Fixed
- **Helm: hub upgrades no longer crash-loop on "pool timed out" to the data DB.** The
  bundled TimescaleDB allows 25 connections, the hub's data pool defaulted to 25, and a
  rolling update runs the old and new pod side by side — so the new pod never got a
  connection. The chart now sets `DATA_DB_MAX_CONNS` from `hub.dataDbMaxConns` (default
  10, two pods fit).

## [3.14.2] — 2026-12-03

### Changed
- **Push monitors are checked every tick**, not once per interval: a missed push is
  reported seconds after the interval runs out instead of up to one interval later. Still
  one "no push for …" beat per interval, no spam. The last push is now recorded on the
  monitor itself (`last_push_at`, `last_push_msg`), so a job whose own message starts with
  "no push" is no longer mistaken for the hub's stale beat.
- **Keyword check on an error page** keeps the status message (reason, server/ray, body
  text) and appends `; keyword 'x' not found` when it fits, instead of hiding the 502
  behind the keyword miss.
- **Disabled monitors read "paused"**: `/api/monitors`, the detail endpoint and MCP report
  `status: "paused"` with `up`/`message` null, instead of the last result from before the
  pause. An alert still firing on a paused monitor resolves.

### Fixed
- A push monitor that **never** receives a push no longer stays pending forever: after
  max(2 × interval, 24 h) from creation it goes down with `never pushed since created
  <time UTC>` — catches a wrong token or a CronJob that never ran.

## [3.14.1] — 2026-12-03

### Changed
- **Alert messages say why a check failed.** HTTP/keyword failures are labelled and
  reworded for the person reading the alert, without the URL or library jargon:
  `[timeout 10s] no response from host:443 within 10s`, `[DNS host] domain not found`,
  `[connect host:443] connection refused — nothing is listening on that port`,
  `[TLS host:443] certificate expired on 2015-04-12 (4252d ago)`. A bad status now
  carries the reason phrase, who answered (`Server` header, Cloudflare ray) and the
  first ~150 chars of the body's text: `unexpected status 502 Bad Gateway (from
  cloudflare, ray …): …`. Keyword misses add the status code received.
- **Stale push monitors** say how long since the last push and what it said:
  `no push for 17m (last 15:52 UTC: syncing=21 boot=0)`.

### Fixed
- A push monitor that has **never** received a push stays *pending* instead of going
  DOWN — newly created push monitors no longer fire false alerts before their job is
  wired up.

## [3.14.0] — 2026-11-17

### Added
- **Domain expiry checks (`domain_expiry`).** A new service kind that watches when a
  domain's *registration* runs out — the failure a TLS check cannot see: when a
  registration lapses the registrar parks the domain, every name under it stops
  resolving to you, and whatever your clients keep sending there goes to whoever holds
  it now. The hub asks the registry over RDAP (found through IANA's bootstrap, cached
  for a day) and falls back to WHOIS for TLDs without RDAP, following a thin registry
  to the registrar's WHOIS server when needed. The check goes down once `warn_days`
  (default 14) or fewer are left; the message says the date and which server answered.
  Target is a bare domain; it runs every 12 h by default and never more often than
  hourly, with at most four lookups in flight so a restart does not hammer registries.
  Every RDAP/WHOIS server is passed through the SSRF guard before it is contacted. In
  the UI as "Domain expiry"; over MCP as `create_service` with `kind: "domain_expiry"`.

## [3.13.0] — 2026-11-10

### Added
- **MCP connectors can sign in through Cloudflare Access instead of a PAT.** Behind
  Access with **Managed OAuth** (e.g. a Claude.ai custom connector), set
  `CF_ACCESS_TEAM_DOMAIN` (e.g. `myteam.cloudflareaccess.com`) and `CF_ACCESS_AUD` (the
  Access application's AUD tag, comma-separated for several) and the hub accepts the
  `Cf-Access-Jwt-Assertion` header Access adds. The JWT is verified — RS256 against the
  team's JWKS (cached 1 h, refetched at most once a minute on an unknown key), `iss`,
  `aud`, `exp`/`nbf` with 60 s leeway — and its email is mapped to an **existing** hub
  user, whose RBAC applies unchanged. Nobody is auto-created; service-token JWTs (no
  email) are ignored. Scope is MCP only: `/mcp` and the MCP server's in-process API
  calls; the web UI and the rest of the API keep login + 2FA/passkeys. Writes made this
  way are recorded in the audit log under the JWT's email, and the `GET /mcp`
  self-check says Cloudflare Access is supported. Helm: `hub.cfAccess.teamDomain` /
  `hub.cfAccess.aud`. Unset = behaviour unchanged.

## [3.12.0] — 2026-10-23

### Changed
- **Tailscale tailnets are reachable by default.** CGNAT (`100.64.0.0/10`) is now treated
  like private ranges: allowed unless `EGRESS_POLICY=strict`, so probes to `100.x.y.z`
  tailnet hosts work without setting `EGRESS_ALLOW_CIDRS`. The Alibaba metadata IP
  `100.100.100.200` inside that range stays blocked, as do loopback, link-local/metadata,
  unspecified, multicast and broadcast.

## [3.11.0] — 2026-10-23

### Added
- **`EGRESS_ALLOW_CIDRS` lets the hub monitor hosts on a Tailscale tailnet.** The SSRF
  guard always blocked CGNAT (`100.64.0.0/10`), so every TCP/HTTP/DB probe to a tailnet
  address (`100.x.y.z`) went down with "egress blocked". List the ranges to open
  (comma-separated, e.g. `100.64.0.0/10`); IPs inside them skip the CGNAT/private checks
  for probes, webhooks and the S3 backup endpoint, and redirects are still re-checked at
  every hop. Loopback, link-local/cloud metadata (`169.254.0.0/16`, `fe80::/10`,
  `100.100.100.200`), unspecified, multicast and broadcast stay blocked even inside a
  listed range. Helm: `hub.egressAllowCidrs`. Unset = behaviour unchanged.

## [3.10.3] — 2026-10-08

### Fixed
- **Workspace and cluster chips in the Hosts table no longer wrap** ("senprints-\nprod",
  "k8s-\nhanoi"); a chip is one token and stays on one line.

## [3.10.2] — 2026-10-08

### Changed
- **Service names are set in the UI font, not monospace.** A service name is a label a
  person typed (often with Vietnamese diacritics), not an identifier; in JetBrains Mono
  at 14px it read heavy and wide and made every row tall. Names are now Inter 13px
  medium, the kind icon is a step smaller, and numbers stay monospace.

## [3.10.1] — 2026-10-08

### Fixed
- **Incident cards no longer leave a hole.** One host down beside eight hosts over
  threshold left an empty card-height gap under the shorter card; the cards now flow in
  columns and each takes only its own height.

## [3.10.0] — 2026-10-08

### Added
- **Overview lists the incidents behind the numbers.** The action tiles said
  "2 hosts down" and stopped there; the Overview now has an Incidents block under them
  with four cards — hosts down (since when, agent version), hosts over threshold (the
  breaching metric and the others alongside), services down (last check message, how
  long, recent uptime) and alert rules firing (for how long, which channels). Each row
  opens the host, service or rule; each card shows at most five and links to the
  filtered list for the rest, so the page stays one screen. Cards with nothing in them
  are not shown, and when nothing is wrong the block is a single "All clear" line. No
  new API calls — the rows are the same records the tiles were already counting.

## [3.9.0] — 2026-10-06

### Changed
- **Each host row carries its own CPU and memory history.** The Infrastructure page
  opened with four charts that overlaid every host — 70 lines on one axis, nothing
  readable, and the host table pushed below the fold. Those charts are gone; each row of
  the Hosts table now has a small sparkline of that host's CPU and memory over the
  selected range, next to its current gauge. Hover for the value and time. (#1)
- **Range picker goes to 7 days and 30 days.** A day is not enough to decide whether a
  host needs more memory or a node can be dropped. The two new ranges read the hourly
  tier the hub already keeps for a year. (#2)
- **The Avg CPU / memory / disk tiles follow the range.** They used to show the latest
  sample while the picker beside them said "24h". Pick 30d and Avg CPU is the 30-day
  mean over the visible hosts; each tile says which range it covers. Systems online is a
  count and stays "now". (#3)
- **Overview shows system health only.** "Operations" and "Account & system" (backup,
  two-factor, database size, workspaces, members) belong to Settings and are no longer
  on the Overview. What remains is in two tiers: large action tiles that tint only when
  the number is non-zero — hosts down / critical / warning, services down, alerts
  firing — and a compact inventory strip underneath. Overview now makes four API calls
  per refresh instead of ten. (#4)
- **"Down" says for how long.** The Hosts table, the Issues chips and the Overview's
  Hosts-down tile show how long a host has been silent (from its last report); the
  Services-down tile shows the longest outage to the hour, from the 24h trend. (#5)

## [3.8.0] — 2026-10-06

### Changed
- **Fleet-wide rules pick their workspaces from a visible checklist, several at once.**
  "All hosts" / "All services" used a bare dropdown that did not say what it was for.
  It is now a list of every workspace you can see, each with its host or service count,
  and more than one can be ticked: saving creates one identical rule per workspace. A
  rule still belongs to exactly one workspace — that is where its permissions live — so
  each created rule is listed, edited, disabled and deleted on its own, and editing an
  existing rule keeps it to one workspace. The wiring summary names every workspace.

## [3.7.0] — 2026-10-06

### Added
- **"For N minutes" on threshold rules.** A rule can now require the metric to stay over
  its threshold for 1 / 5 / 10 / 15 minutes before it fires (`for_secs` over the API,
  0–3600). Every sample in the window must breach — one dip resets the clock, as with
  Prometheus `for:` — and the window must be at least three-quarters covered, so a host
  that came online 20 seconds ago cannot fire a 5-minute rule. Until now the engine
  compared the single latest 5-second sample, every 10 seconds: a CPU spike was a DOWN
  and an UP in the channel a minute apart, all day. New rules default to 5 minutes.
- **Load metrics: `load5`, `load15` and `load_per_core`.** Raw load is only meaningful
  next to the core count — load 8 is a saturated 4-core box and an idle 32-core one —
  so `load_per_core` (load1 ÷ logical cores) is the one to use for a fleet-wide rule,
  e.g. `> 1.5`. A host that has not reported its cores is skipped, never fired on a
  made-up number.

### Changed
- **Threshold notifications say ALERT / STILL ALERT / RECOVERED, and name the host.**
  A fleet-wide CPU rule used to post "🔴 All hosts — DOWN" when one host was hot, which
  readers took as an outage of every host. The headline now names the breaching host
  ("🔴 k8s14-boston — ALERT", or "3 hosts — ALERT"), the condition reads
  "CPU % > 90 for 5 min", and the detail lists each host with its current value.
  Service and offline rules keep UP / DOWN, where the words are literally true.
  Re-notifications now carry 🟠 instead of a second 🔴.

## [3.6.0] — 2026-10-06

### Added
- **Re-notify every 4, 8, 12 or 24 hours.** The cadence menu stopped at one hour, which
  is the wrong scale for a slow condition such as a filling disk: it either nags all day
  or is switched off. The Alerts list prints hour cadences as hours (`every 4h`) instead
  of `every 240m`.

### Fixed
- **Utilisation bars now colour by the workspace's own thresholds.** The CPU / memory /
  disk gauges on the Hosts table, the Top-load panel and the cluster node table had
  70% (or 75%) hard-coded as the amber line, while the Needs-attention triage used the
  workspace's `*_warn` / `*_crit` (default 80 / 90). So a disk at 73% read amber on a host
  the same page called fine. One set of numbers decides both now, and raising a
  workspace's threshold is reflected in the bars.

## [3.5.0] — 2026-10-02

### Added
- **Alert on disk usage.** `disk_percent` joins `cpu_percent`, `mem_percent` and `load1`
  as a host threshold metric, in the rule editor and over the API. A filesystem that
  fills takes the machine down with it and, unlike CPU or load, never recovers on its
  own — it is arguably the most important host metric to be told about, and the engine
  had no way to express it. The agent has always collected the numbers; nothing read them.

### Fixed
- **An alert rule naming a metric the engine cannot evaluate is now rejected with 400.**
  `condition` is stored as raw JSON and was never validated, so a rule like
  `{"metric":"disk_percent",...}` was accepted, listed, and offered a Test button — while
  evaluation fell through to doing nothing. A rule that looks configured and silently
  never fires is worse than no rule, because it is believed. The metric allowlist is also
  now asserted against the engine itself, so the two cannot drift apart again.

## [3.4.0] — 2026-10-02

### Fixed
- **Sizes above a gigabyte were still shown in megabytes.** `pg_size_pretty` only steps up
  a unit at ten times it, so the biggest numbers on Data & retention read "3125 MB" and
  "7968 MB". Every size is now formatted from raw bytes and switches at one gigabyte.
- **Deleting a host or a service left all of its data behind.** The two databases are
  linked only by id at the application layer, so `DELETE FROM systems` removed the config
  row and nothing else — every metric that host ever pushed stayed until retention
  expired, which for the hourly tier is a year. Invisible, unnameable, and unreachable by
  any query. Deleting a system now clears its rows from all six metric tiers, and deleting
  a monitor clears its heartbeats. Best-effort: the delete itself still succeeds, and
  anything missed ages out exactly as before.

### Added
- **A compression ratio next to each tier's size.** Compression silently did nothing at
  all until 3.3.1 — the policy existed, the code said it was enabled, and no part of the
  page would have shown otherwise. A tier that ought to compress and shows no ratio is a
  tier whose policy never ran.

### Changed
- `kube_metrics_1m` moves to 6-hour chunks. Retention drops whole chunks, so a chunk only
  goes once *all* of its data is past the window — day-sized chunks against a two-day
  window meant holding up to three days. On a tier producing ~1.3 GB/day that overshoot
  was over a gigabyte; measured, it was holding 2.33 days against a 2-day policy.

## [3.3.2] — 2026-10-02

### Fixed
- **The eviction warning on Data & retention rendered as scrambled text.** The paragraph
  is a flex container, which was harmless when it held an icon and one run of text — but
  every `<strong>` and `<code>` added to it became its own flex item, so the sentence was
  laid out as a row of disconnected fragments. The prose is wrapped in a single element
  again.
- That warning also still named `kube_rollup_1h`, a table 3.3.0 renamed, and its last
  sentence stopped mid-thought.
- **The two database totals had no thousands separator**, so the largest numbers on the
  page ("3380 MB", "9796 kB") were the only ones that were hard to read — every per-tier
  size already went through the formatter.

### Changed
- **Cluster charts offer 30d, 90d and 1y.** The 7-day cap dated from when the only k8s
  table was the per-container detail one; the hourly rollup now keeps a year and the API
  already routed those ranges to it. A long range simply starts wherever that tier does.

## [3.3.1] — 2026-10-02

### Fixed
- **3.3.0 could not be installed over an existing database.** Its migration rebuilt an
  index on the hourly Kubernetes rollup, and TimescaleDB refuses `CREATE UNIQUE INDEX` on
  a hypertable that has compression enabled — uniqueness cannot be enforced across
  compressed chunks. The hub exited with *"operation not supported on hypertables that
  have compression enabled"* and the upgrade rolled back cleanly, so no data was affected,
  but no 3.3.0 install could start. The index is now carried across under its new name
  instead of being rebuilt; the layout optimisation it was reaching for needs its own
  migration that decompresses deliberately.
- The upgrade check never enabled compression, so it tested a database no running hub ever
  has — and it invoked `psql` without `ON_ERROR_STOP`, which meant a failing statement was
  shrugged off and the check still reported success. Both are fixed: it now mirrors the
  hub's compression settings, compresses a chunk, and fails on the first SQL error.

## [3.3.0] — 2026-10-02

### Changed
- **One ladder for every metric, and every table says what it holds.** Host metrics had
  five rungs, Kubernetes had three, and they shared neither names, mechanism nor
  reasoning. Both now step `raw → 1 minute → 1 hour`, and the tables are named for their
  resolution: `system_metrics_5s`, `system_metrics_1m`, `system_metrics_1h`,
  `kube_metrics_1m`, `kube_metrics_1h`, `container_metrics_5s`. A table called
  `system_metrics` sitting next to `system_metrics_1m` gave the reader no way to tell
  which one was finer.
  The middle rungs earned nothing: every range the UI offers buckets to 1m, 2m, 5m, 10m,
  15m, 1h, 6h or 1d, and a tier serves any bucket that is a multiple of it — so raw, 1m
  and 1h cover all of them. `heartbeats` keeps its name on purpose: a row there is one
  service check, not a sample on a clock, and its interval is per-monitor.
  Kubernetes has no sub-minute rung because it cannot have one. Its samples come from
  metrics-server, which defaults to 60s and documents 15s as the floor since that is what
  kubelet itself computes; polling faster returns the same number repeatedly. The 60s
  detail table therefore *is* the 1-minute tier, and it keeps pod and label detail for
  drill-down.
- **Retention per tier**: 8 hours raw, 2 days at 1 minute, 365 days at 1 hour — the same
  shape for hosts and clusters.

### Fixed
- **The hourly tier can finally hold a year.** `system_metrics_1h` was a continuous
  aggregate built on a chain of other aggregates, and a continuous aggregate cannot be
  `ALTER`ed — so adding any metric column dropped and rebuilt the whole chain, after
  which the hourly tier could only refill from the 45-day tier below it. It was holding
  **43 days under a 365-day policy**, and would have silently reset again on the next
  upgrade that touched a column. The rollups are now plain tables filled by a background
  job, so a new column is an `ADD COLUMN` and the history stays. The migration copies the
  existing hourly rows out *before* dropping the old chain; `scripts/check-upgrade-ladder.sh`
  asserts that on a populated database.
- **Compression now actually applies.** `add_compression_policy` errors when a policy
  already exists, and every error in that startup path is swallowed, so a changed interval
  silently never landed on an existing install. This shipped in 3.2.0 as "compress k8s raw
  after 1 day" while the old 2-day policy stayed in force — and since that tier is only
  *kept* 2 days, every chunk was dropped at the exact moment it became eligible. The tier
  was 100% uncompressed while the code said otherwise.
- `container_metrics` lost its retention policy entirely in 3.2.0 when its (unread) rollup
  ladder was removed, leaving it to grow without limit. It is covered again.

### Removed
- The 5- and 15-minute host rungs and the 5-minute Kubernetes rung, with the continuous
  aggregates, refresh jobs, compression policies and retention policies that came with
  them.

## [3.2.0] — 2026-10-01

### Fixed
- **Cluster charts no longer lose their history.** Picking `7d` or `30d` on a cluster
  drew a full-width axis with only the last ~2 days of data on it. Nothing was broken in
  the chart: the data really had been deleted, every night, for three weeks. K8s metrics
  were stored in one per-container table sampled every 15 seconds with no downsampling
  at all, which grew about 4.7 GB per day; that pushed the database into its 20 GB cap,
  and cap eviction then reclaimed space from the largest table — the same one. Its stated
  14-day retention was really holding 2.3 days. K8s metrics now roll up the way host
  metrics always have (raw → 5-minute → 1-hour), so a long lookback costs about 1.3 GB a
  year instead of 4.7 GB a day, and long ranges are answered from the rollups rather than
  by scanning tens of millions of raw rows — which is also why the busiest cluster's 7-day
  chart used to time out instead of merely being slow.
- **Deleted two tables nothing ever read.** `kube_namespace_stats` and
  `kube_deployment_stats` were written on every scrape and had no `SELECT` anywhere in the
  hub — the namespace and workload breakdowns are aggregated on read from the container
  table, which already carries those columns. They held 5.6 GB of a 17 GB database, so
  they were not merely idle: they are what kept the cap tripping and therefore what got
  real cluster history evicted in their place.
- **Cap eviction can no longer eat the long-term tiers while cheap detail remains.**
  `system_metrics_1h`, `kube_rollup_1h` and `heartbeats` are now considered only once every
  other tier is exhausted. Largest-tier-first happened to spare them while they were small,
  but a year of hourly rollup eventually becomes the largest table, at which point the old
  rule would have started deleting the one history worth keeping.
- **Eviction says what it deleted.** The audit entry was `freed 4.7 GB (1 chunks)` — the
  same line every night, never naming a table or a date, so nothing connected it to the
  charts that were visibly cut short. It now names each tier and how far up it cut.
- **K8s history is included in backups.** `kube_rollup_1h` is built from raw samples that
  are kept days, so once those age out it is the only copy — and backups contained no
  cluster data at all.

### Added
- **"Has" column on Data & retention.** Next to each tier's configured window, the age of
  the oldest row actually stored, highlighted when it falls short. The page could only ever
  show intent, and intent and reality had quietly diverged everywhere that mattered:
  k8s containers said 14 days and held 2.3; the hourly host rollup said 365 days and held
  44, because rebuilding the rollup chain (which any new metric column forces) can only
  refill it from the tier below.

### Changed
- **Cluster sampling now defaults to 60 seconds** instead of 15. Four times less data for
  a resolution nobody reads cluster-wide trends at.
- **K8s raw retention is 2 days, declared.** It was already being evicted to ~2.3 days
  every night; the limit is now honest rather than an invisible side effect of running out
  of room. The 5-minute tier covers a week and the 1-hour tier a year.
- K8s rollups are plain tables filled by a background job, not continuous aggregates. A
  continuous aggregate cannot be `ALTER`ed, so adding one metric column drops and rebuilds
  the whole chain — which is exactly how the 365-day host rollup came to hold 44 days.
- Tiers on Data & retention are ordered along the ladder instead of by size (it used to
  read raw → 15m → 1m → 5m → 1h), and tier groups with no data at all are hidden.
- Removed the container-metrics rollup ladder: four continuous aggregates with refresh,
  compression and retention jobs that no read path ever queried.

## [3.1.2] — 2026-09-23

### Added
- **Opening `/mcp` in a browser now tells you whether it works.** The endpoint only
  speaks POST, so a browser got a bare `405` with an empty body — which cannot
  tell apart a hub that is down, a gateway in front of it refusing the request,
  and a token the hub rejected. Those three are fixed in three completely
  different places. A `GET` now answers a small JSON self-check that separates
  them: a redirect to a login page means the block is in front of the hub;
  `"authenticated": false` means the hub is up and the token is the problem; an
  identity and a tool count mean an MCP client will work. It answers without
  credentials on purpose — that is the case it exists for — and tells an
  anonymous caller nothing beyond the server name, transport and protocol.

## [3.1.1] — 2026-09-23

### Changed
- **The MCP server now tells an assistant what the objects are, not just what the
  calls take.** Three fields carried closed sets of values that lived only in the
  server: a check's `kind` was described as "http | tcp | ping | …", an alert
  rule's `condition` as "threshold condition", and a channel's `config` as "call
  the API first". An assistant reads the schema and nothing else, so each of
  those was a field it had to guess at — and the hub rejects anything outside the
  set. All three are spelled out now (twelve check kinds, seventeen channel
  providers, and the metric/operator names a threshold accepts), and a test
  compares them against what the handlers actually allow.
- **An orientation is handed over when a client connects** (MCP's `initialize`
  instructions): what a workspace, system, service, channel and alert rule are,
  and the order they have to be built in — an alert rule needs its channels to
  exist first. A flat list of thirty tools cannot carry that, and without it an
  assistant's first attempt at wiring up an alert tends to fail on the ordering.

### Added
- **`channel_types` tool** — the notification providers this hub supports and the
  `config` fields each one needs. Guessing them produces a channel that saves
  cleanly and then silently never delivers.

## [3.1.0] — 2026-09-23

### Added
- **The MCP server now covers the whole API, so an assistant can actually operate
  the hub.** It shipped with six tools against ninety-odd endpoints: an assistant
  could list hosts and services, but not read a host's metrics, create a check, or
  wire up an alert — the things you would ask it to do. Alongside the curated tools
  (now twenty-nine, each with a proper input schema) there is `api_request`, which
  dispatches any method and path into the hub's own router in-process: the same
  handlers, the same permission checks, the same audit trail, with no network hop.
  Every endpoint is reachable from an MCP client, including ones added later, and
  `list_endpoints` returns the route map to go with it. Permissions are unchanged —
  a token still acts as its owner, so scope an assistant by issuing its token to a
  service account with membership only where it belongs.
- **New curated MCP tools** for the everyday jobs: host metrics and containers,
  Kubernetes summaries, a service's full detail and its raw probe history, alert
  rules and channels, the audit log, and create / edit / delete for service checks,
  alert rules and notification channels.

### Fixed
- **Writes made with an API token were missing from the audit log.** The log
  resolved who was calling from the session cookie only, so anything driven by a
  personal access token — your own scripts, and everything an AI assistant does —
  changed the system without leaving a trace, while the same change made in the UI
  was recorded. Both paths are recorded now, under the token owner's name.

### Documentation
- `docs/API.md` listed 42 of the hub's 98 routes; the endpoint tables and the MCP
  section have been brought up to date.

## [3.0.17] — 2026-08-27

### Changed
- **Percentage charts now scale 0-100 instead of auto-fitting the data.** Only the
  time axis was configured, so the value axis silently rescaled itself to whatever
  the data happened to span. A host idling between 12% and 18% had that six-point
  band stretched over the full panel height and read as violent swings, and two
  hosts side by side were drawn against different implicit scales, so their charts
  could not be compared by eye. CPU, memory, disk, swap and disk-utilisation panels
  — on a system, across the fleet, and for containers — now share one fixed 0-100
  axis. Charts without a natural ceiling (latency, memory in bytes, network
  throughput, cluster CPU cores) still fit themselves to the data.

### Fixed
- **Local development ran a different PostgreSQL major than production.** The v3.0.0
  release pinned the Helm chart to TimescaleDB 2.17.2-pg16 so that a moving
  `latest-pg*` tag could never hand a running cluster a new major that refuses to
  start on its existing data directory — but `docker-compose.yml` and three of the
  check scripts were missed and stayed on PostgreSQL 18. Everything is pinned to the
  same image now. **If you run the local Docker stack**, its volume holds a
  PostgreSQL 18 data directory that PostgreSQL 16 will not open: run
  `docker compose down -v` before starting it again. Deployments are unaffected —
  the chart already used the pinned image.

## [3.0.16] — 2026-08-26

### Added
- **Pick notify channels while creating a service and the alert rule is created with
  it.** Adding a check and wanting to be told when it breaks is one intent, but it took
  two trips — create the service, then build a rule by hand under Rules. The new
  **Alert me when it goes down** step creates the obvious rule (this service is DOWN →
  notify the channels you picked) in the same submit. Optional; anything more specific
  (thresholds, re-notify, workspace-wide scope) still belongs in the rule editor. Offered
  only while creating — an existing service already lists its rules on its own page.
  If the service is created but its rule is refused, the form says so and stops rather
  than letting a retry create a second service.

### Changed
- **Alert menu: Rules now sits above Events** — Rules is the thing you configure, Events
  is the log it produces.

## [3.0.15] — 2026-08-26

### Changed
- **"Test rule" sends that rule's own notification, in both shapes.** It used to send a
  generic "your channel is wired up correctly" message, which proved the webhook was
  reachable and told you nothing about the rule. It now builds the payload from the rule
  through the same code the live alert engine uses — monitor name, workspace, condition,
  probed URL — and sends the DOWN page *and* the matching UP recovery, so both can be
  eyeballed before you rely on them. Only `detail` differs, saying plainly that it is a
  test and nothing is wrong.
- **Release notes on the About page render as Markdown, and show when you are up to
  date.** They were dumped raw into a `<pre>` (asterisks, backticks and link syntax all
  visible) and only appeared when a newer release existed — so the moment you were
  current there was no way to read what changed in the version you are running.
- **The service editor uses the whole window.** New/Edit service was locked to a
  720px column, which left most of a wide screen empty and squeezed the HTTP headers and
  body into a slot far smaller than what people paste into them. Sections are now cards
  in a 2-up grid, with HTTP options and Meta spanning the full width and bigger textareas.

### Fixed
- **The webhook payload was missing the probed URL** added in 3.0.13. The default JSON
  body has an explicit key list, so the new field never reached it. Custom body templates
  also gained `{{endpoint}}`, and the channel form's hint now lists every placeholder
  (`{{message}}`, `{{title}}`, `{{status}}`, `{{endpoint}}`) instead of only `{{message}}`.

### Added
- `scripts/check-rule-test.sh` — stands up a webhook sink, creates a monitor, channel and
  rule, then asserts exactly two deliveries carrying the right status, target, workspace,
  condition, endpoint and titles.
- `scripts/check-markdown.mjs` (in CI) — the release-notes renderer is the one place
  remote text reaches `v-html`, so its escaping is tested: script tags, `img onerror`,
  `javascript:`/`data:` hrefs, attribute break-out, and HTML inside code spans.
- `check-console-errors.sh` also opens `/about` and `/monitor/new`.

## [3.0.14] — 2026-08-26

### Fixed
- **"Test rule" failed with `UUID parsing failed: invalid character '['`.** The request
  URL interpolated a `computed` ref instead of its value, so it was sent to
  `/api/alerts/[object Object]/test`. The button shipped broken in 3.0.13; per-channel
  **Send test** was never affected.

### Added
- **Frontend lint (`npm run lint` in `frontend/`, "Lint (frontend)" in CI).** There was no
  JS lint at all, which is why the bug above got through: a ref used without `.value`
  compiles fine, and the browser check could not see it either because the failure was
  caught and rendered as UI text rather than reaching the console. The config is
  deliberately tiny and carries no style rules — `vue/no-ref-as-operand` (verified
  against this exact bug), `no-undef`, unused vars. Errors block CI; warnings do not.
- `UplotChart` joined series names on a literal U+0001 control character, now written as
  an escape — same behaviour, one less parser warning.

## [3.0.13] — 2026-08-26

### Fixed
- **A read-only admin could be given a workspace role and get nothing for it.**
  `rbac::role_in` returned `Viewer` for anyone with `read_all` and returned early, so it
  never looked at memberships — you could make them the *owner* of a workspace in the
  Members UI, the grant would save, and they would still be read-only there. `read_all`
  is now a **floor**: viewer everywhere at minimum, raised by an explicit membership on
  the workspaces where that person is meant to work. Nothing is granted implicitly —
  with no membership they still read everything and write nothing, and Remote SSH still
  needs an owner membership carrying the exec capability. The Members dialog also hid
  the workspace picker for read-only admins, which made the grant impossible to give in
  the first place; only full admins have nothing to configure there now.
- **Member edits applied the instant you touched a dropdown.** Changing a role or ticking
  Remote SSH fired the request immediately, so a mis-click was live before you noticed.
  The slide-over now edits a draft: **Save changes** is disabled until something differs,
  only changed fields are sent, and closing with unsaved work asks first. Reset password
  is unchanged — it is its own explicit action.

### Changed
- **Notifications say UP / DOWN / STILL DOWN** instead of RECOVERED / ALERT / STILL
  FIRING — the same words the rest of the product uses for a host or service. The word
  also feeds the `{{status}}` placeholder in custom webhook templates and the webhook
  JSON `status` field, so update anything matching the old strings.
- **Alerts now tell you what was probed.** The notification carries the monitor's target
  — labelled `URL` for http, `Target` for host:port — so the first move after a Discord
  ping is not "open the app and find the URL". Connection-string targets (postgres,
  mysql, mongodb, redis, rabbitmq) are masked to `scheme://user:***@host` before they
  leave the hub.
- **The "Alert rules" chip on a service or host names the channels it pages**, or says
  **No channel** in red when the rule sends nowhere. It used to say "This service" — the
  page you are already looking at. Scope is mentioned only when the rule is
  workspace-wide.
- **The rule editor uses the full width** (it capped itself at `max-w-4xl` even though the
  shell already caps content at 1440px) and gained a **Test rule** button that fires the
  whole rule at every channel attached to it, reporting which one failed. The existing
  per-channel Send test only proves one channel's credentials.
- **Workspaces: the create form moved to the left**, under the description — pinned right
  it drifted off-screen on a wide window.

### Added
- `scripts/check-readall-membership.sh` — proves `read_all` reads everywhere and writes
  nowhere, that an explicit owner membership does grant writes on that one workspace, and
  that it does not leak to any other.
- `console-errors.py` accepts a `##<js>` suffix on a route to run a snippet once the page
  settles; the check now opens the member slide-over, whose logic loading a route never
  executed.

## [3.0.12] — 2026-08-25

### Changed
- **Remote SSH (the interactive console) is now on by default on the agent side.** The agent
  binary already defaulted to opening the reverse tunnel, but the Helm chart and the
  `/pub/agent.yaml` installer both pinned `ALLOW_SHELL=0`, so on Kubernetes it stayed off no
  matter what the binary did. The chart now emits **no** `ALLOW_SHELL` env at all by default
  and only writes `ALLOW_SHELL=0` when you opt a host out with `allowShell: false` — so
  upgrading the agent is enough to enable it, with no stale `0` left behind in an existing
  pod spec.
- **This does not widen who can open a shell.** The tunnel is a forward-only byte pipe to the
  node's own sshd; the hub stores no usable SSH credential. Opening a console still requires
  the **owner** role *plus* the separate **Remote SSH** capability on that membership
  (`rbac::require_exec`), a step-up password, and the host's own SSH auth. A viewer or editor
  with the capability set is still refused.

### Fixed
- **The Remote SSH permission was invisible unless the member was already an owner.** The
  checkbox in Members → Workspace access only rendered for `owner` rows, so for an editor or
  viewer it disappeared entirely and read as "this product has no such permission". It is now
  always shown for any member, disabled with "requires the **owner** role in this workspace"
  when it does not apply, and labelled **Remote SSH** rather than "Shell access".

### Added
- `scripts/check-exec-rbac.sh` — boots a hub on throwaway databases and asserts the whole
  gate: an owner without the capability gets 403, with it gets past the gate, a viewer with
  it is still refused, revoking closes it again, anonymous is 401 — plus that the chart emits
  no `ALLOW_SHELL` by default and `/pub/agent.yaml` ships `1`.
- `scripts/check-console-errors.sh` now also opens `/members`, `/workspaces`, `/fleet` and
  `/metrics`.

## [3.0.11] — 2026-08-25

### Performance
- **The Clusters page no longer makes Postgres read the whole metrics history.** Every
  "what does this cluster look like right now" query took the newest snapshot with an
  unbounded `max(time)` fed through a CTE, which gives TimescaleDB nothing to exclude
  chunks on — so each one scanned all 14 days of `kube_container_stats`, the largest table
  in the product (one row per container per snapshot), and the page re-ran it every 8
  seconds. The roll-up behind `/api/kube/summaries` also aggregated with
  `GROUP BY system_id` over a cluster-id list, which cannot use the
  `(system_id, time DESC)` index. Both are fixed: one indexed lookup per cluster
  (`LATERAL`) plus a freshness bound, measured at **1 chunk read instead of 8**.
  A cluster that has not reported for 6 hours now shows no usage numbers instead of
  hours-old ones; it was already flagged offline.
- **The same fix applied to the hottest read in the product, `/api/systems`** — the query
  behind the Dashboard, Systems, Clusters and Fleet pages. It used `DISTINCT ON (system_id)`
  across a host-id list to keep each host's newest sample, which sorts every matching row
  of `system_metrics` (the raw tier, one row per host per 5s) just to discard all but the
  last. Now one indexed lookup per host, bounded to 6 hours.
- **`/api/monitors` and the mini uptime bars.** The latest heartbeat per monitor had the
  same `DISTINCT ON` sort, and the 40-beat uptime bar used
  `row_number() OVER (PARTITION BY monitor_id ORDER BY time DESC)` — which sorted the
  *entire* `heartbeats` table before throwing away everything past the 40th row per
  monitor. Both are per-monitor index scans now. The MCP `list_monitors` tool got the same
  fix. Monitor up/down state is still read without a time bound, so a monitor that has been
  quiet for weeks still reports a state.
- **Polling backed off to match how fast the data actually changes.** Clusters 8s → 30s,
  Dashboard 10s → 30s (one refresh there is ~10 API calls), cluster detail 8s → 20s
  (5s while a live range is selected). The cluster agent only snapshots every 15s, so the
  faster cadences were re-running the heaviest queries for data that had not changed.

### Added
- `scripts/check-latest-row-queries.sh` — proves the new "latest row per id" reads answer
  identically to the old ones against a throwaway TimescaleDB, and asserts from `EXPLAIN`
  that they read fewer chunks and no longer sort the hypertable.
- `scripts/check-kube-stats.sh` now covers `/api/kube/summaries` and asserts chunk
  exclusion, so this regression cannot come back unnoticed.

## [3.0.10] — 2026-08-19

### Fixed
- **Data & retention showed an empty "Keep for" box for every rollup tier** (1m/5m/15m/1h,
  system + container). The policies were there and pruning correctly — but a rollup is a
  continuous aggregate, and TimescaleDB records its retention job against the
  *materialization* hypertable (`_materialized_hypertable_7`), not the view name, so the
  lookup found nothing. It now resolves the view through
  `timescaledb_information.continuous_aggregates`.

### Documentation
- README documents the **cluster detail page** (Workloads / Nodes tabs, group-by node,
  drill-down), `docs/README.md` lists the repo's **check scripts** and what each proves, and
  CLAUDE.md records two hard-won rules: a green build is not a working page (run
  `scripts/check-console-errors.sh`), and rollup jobs must be resolved via the
  materialization hypertable.

## [3.0.9] — 2026-08-19

### Changed
- **The chart warns when `image.tag` is pinned to something other than the chart version.**
  `--set image.tag=X` is stored in the release and every later `--reuse-values` replays it, so
  upgrading the chart silently kept running the old image. `helm upgrade` now prints which
  image will actually run and how to clear the pin (`--set image.tag=""`). `deploy/README.md`
  documents the trap.

## [3.0.8] — 2026-08-19

### Fixed
- **Cluster page was blank in 3.0.7** with `ReferenceError: p is not defined`: a helper was
  written `const usageCls = (p) = (...)` — an assignment, not an arrow function. Valid JS, so
  `vite build` accepted it; it threw at setup and killed the whole page.
- New guard `scripts/check-console-errors.sh`: boots the hub against throwaway databases,
  seeds a k8s cluster + nodes, then opens every main route (including the cluster page, its
  Nodes tab and a drill-down) in headless Chrome and **fails on any console error or uncaught
  exception**. Verified to fail on the 3.0.7 code and pass on the fix.

## [3.0.7] — 2026-08-19

### Added
- **Nodes section on the cluster page** — one row per node, merging the per-node DaemonSet
  agent's host metrics (online, CPU %, memory, disk, vCPU, agent version) with the cluster
  agent's per-node pod stats (pods, pod CPU, pod memory, restarts); click a row to open that
  node's host page. Also **group by "Node"** in the breakdown (table + overlay charts).

### Changed
- **Cluster page is split into Workloads / Nodes tabs** (`?tab=nodes`). A 26-node cluster's
  node table used to push the workload breakdown off-screen, so people never found it.
- **Drill-down is impossible to miss**: clicking a namespace/workload scrolls its container
  list into view behind a labelled focus bar (`Containers · <scope> · N containers` + back
  button), and long tables scroll inside the card with a sticky header (new `max-height` on
  DataTable) instead of pushing the page.
- **Faster image builds**: prebuilt `cargo-chef` image, `npm ci`, a `.dockerignore` (a
  host-built `frontend/dist` in the context was busting the cached `npm run build` layer),
  and the Docker layer cache moved from the 10 GB GHA cache to GHCR — shared by `ci.yml` and
  `release.yml`, so a release reuses what the main build just produced. Measured locally:
  warm build 310s → 99s; in CI the hub image job went 338s → 190s. Guarded by
  `scripts/check-build-cache.sh`.

## [3.0.6] — 2026-08-19

### Fixed
- **`helm upgrade` silently kept the old image**: the chart pinned `image.tag` in values, so
  an upgrade with `--reuse-values` replayed the tag recorded at install time (e.g. `3.0.2`)
  and the Deployment never moved — Helm reported success while nothing changed. `image.tag`
  now defaults to `""` and the templates fall back to the chart's `appVersion`, so
  `helm upgrade --version X` lands image X. Same fix in the agent chart. `deploy/README.md`
  gains an **Updating** section (prefer `--reset-then-reuse-values`).

## [3.0.5] — 2026-08-19

### Added
- **Nodes section on the cluster page** — one row per node of the cluster, merging the
  per-node DaemonSet agent's host metrics (online, CPU %, memory, disk, vCPU, agent version)
  with the cluster agent's per-node pod stats (pods, pod CPU, pod memory, restarts). Click a
  row to open that node's host page. Nodes appear even if only one of the two agents reports.
- **Group by "Node"** in the cluster breakdown (table + overlay charts), alongside
  Namespace / Workload / Label.

## [3.0.4] — 2026-08-19

### Changed
- **Cluster cards: the workspace and agent-version badges are legible** — both were dimmed
  (`text-muted`/`text-faint`) next to the bright Kubernetes version; they now use the same
  full-contrast badge style.

## [3.0.3] — 2026-08-19

### Fixed
- **Non-admin members got 500 on every host and cluster page** ("Failed to load cluster
  stats (500)", `mismatched types; Rust type i64 … is not compatible with SQL type INT4`).
  The membership check behind system/kube endpoints decoded Postgres' `SELECT 1` (INT4) as
  `i64`. Admins never hit it — they short-circuit on read-all — so only workspace
  viewers/editors saw the failure. New guard: `scripts/check-viewer-system-access.sh`
  (verified to fail with the old code and pass with the fix).

## [3.0.2] — 2026-08-19

### Added
- **`hub.publicHttps` (default `true`)** — the scheme the hub advertises to browsers
  (`PUBLIC_URL` + passkey `WEBAUTHN_ORIGIN`) is now independent of `hub.ingress.tls`, because
  HTTPS is usually terminated **upstream** (Cloudflare, an external LB) which then talks plain
  HTTP to the origin. Previously such a deployment pinned the passkey origin to `http://host`
  while the browser reported `https://host`, so **passkey registration/login failed** unless
  you enabled Ingress TLS you didn't want. Set `hub.publicHttps=false` only for a genuinely
  plain-`http://` hub. `deploy/README.md` gains a "Behind Cloudflare" section.

## [3.0.1] — 2026-08-19

### ⚠️ Breaking / Removed
- **Removed the `:auto-update` image channel and the in-cluster self-updater** (hub
  self-patch + agent self-restart). Updates are now driven **externally**: bump `image.tag`
  (or track a moving tag like `:latest`/`:main` with `pullPolicy: Always`) and `helm upgrade`
  / let GitOps roll it. The chart's `autoUpdate` value, the self-patch ServiceAccount/RBAC,
  and `deploy/autoupdate-*.yaml` are gone; the hub's `RollingUpdate` keeps redeploys gap-free.

### Added
- **Install Helm charts from the public OCI registry — no `git clone`**:
  `helm install vantage oci://ghcr.io/the-last-devops/charts/vantage --version <ver>` (hub) and
  `…/vantage-agent` (agent). Published per release tag.
- **Manual "Evict now"** — `POST /api/admin/data-cap/enforce` runs one eviction pass on
  demand (+ a button on Data & retention when over cap).
- **Parameter tables in `deploy/README.md`** for every Helm value (hub + agent) and every
  hub/agent environment variable, plus a Docker Compose env table.

### Changed
- **Data-cap eviction is size-aware**: reclaims from the **largest tier's oldest chunks
  first** (re-evaluated each round) instead of globally-oldest — so a runaway tier (e.g.
  per-container k8s stats) shrinks before a year of tiny heartbeat/rollup chunks.
- **Served `/pub/agent.yaml`** takes an image `tag` param (default `:latest`) instead of an
  auto-update toggle; the Add-System UI shows a tag selector.
- **Data & retention UI**: tiers sorted by size (desc) within each group, sizes get thousands
  separators, large tiers are coloured (red ≥ 1 GiB, amber ≥ 256 MiB), and the storage-cap
  meter shows the **true** over-cap ratio (was clamped to 100%, hiding a 3× overage).
- Example hosts in docs/templates use a neutral `vantage.example.com` (no company domains).
- **Helm object names no longer depend on the release name**: always `vantage-hub`,
  `vantage-db-config`, `vantage-db-data`, Secret `vantage`, `vantage-hub-tls` — so
  `helm install lm …` no longer produces `lm-hub`. One Vantage release per namespace.
  Upgrading a differently-named release renames the objects and leaves the old PVCs behind.
- **`deploy/README.md`**: prerequisites for a Kubernetes install (Helm ≥ 3.8, amd64 nodes,
  StorageClass, ingress controller) and a **Troubleshooting** section (migration error,
  `lm-*` names, Pending pod, external TimescaleDB, ingress TLS scheme).

### Fixed
- **Auto-evict never converged when over cap**: the enforcer judged progress by a before/after
  `pg_database_size` compare, which fast concurrent ingest defeated — it bailed after ~1 drop
  while multiples over the limit. It now counts chunks actually dropped.
- **`kube_container_stats` (and other tiers') retention could stay stuck at an over-large
  window**: `add_retention_policy` silently no-ops when a policy exists, so old defaults
  persisted. `setup()` now converges the built-in default for any tier the admin hasn't
  overridden (UI overrides are recorded and respected).
- **Fresh Helm/Docker installs failed to start**: the squashed config migration (from
  `pg_dump`) blanked `search_path`, so sqlx could not record `_sqlx_migrations` on the same
  connection and the hub died with `relation "_sqlx_migrations" does not exist`, rolling the
  migration back and crash-looping. The migration now sets `search_path` to `public`, and
  `scripts/squash-migrations.sh` rewrites that line so a re-squash can't reintroduce it.
  New guard: `scripts/check-fresh-install.sh` runs the real hub binary against throwaway
  config/data databases (psql-based checks can't catch it — each file is its own session).

## [3.0.0] — 2026-07-09

First GA release — production-hardened, with the Kubernetes cluster monitoring built out
over the 2.3.x line.

### ⚠️ Breaking
- **Migrations are squashed into a single consolidated schema per database** (config + data).
  This resets migration history, so **v3 requires a FRESH database** — do NOT point it at an
  existing 2.x database (sqlx will refuse: "migration 1 … has been modified"). New installs
  only. The consolidated schema is byte-for-byte the end state of the old chain (verified by
  `scripts/squash-migrations.sh`), minus the create-then-drop churn (app_settings, data_cap,
  exec_credentials, dropped columns, the namespace→workspace rename).
- **Helm chart is versioned + images are pinned** (`image.tag: 3.0.0`, `pullPolicy: IfNotPresent`;
  DB images pinned). Set `autoUpdate: true` for the rolling `:auto-update` channel.

### Added
- **DB backup CronJob** (`backup.enabled`), **NetworkPolicy** (`networkPolicy.enabled`),
  **PodDisruptionBudget** (`podDisruptionBudget.enabled`), and a Helm **NOTES.txt**.
- **Cluster agent in the Helm agent chart** (`clusterAgent.enabled`, default on) — a Helm
  agent install now gets the Cluster page's data, not just per-node host metrics.
- **`GET /api/kube/summaries`** — one batched cluster roll-up (Overview + Clusters call it
  once instead of one `/kube/summary` per cluster).
- Readiness probe **`/readyz`** that checks DB reachability (liveness stays static `/healthz`).

### Changed / Hardened
- Hub container: **non-root** (uid 10001) with `CAP_NET_RAW` as a file capability (ICMP ping
  keeps working), resource requests/limits, a liveness probe, and `nodeSelector` amd64.
- **EXEC_APP_SECRET auto-generated and persisted** by the chart (`hub.autoAppSecret`, default
  on) so SSH-key encryption is protected out of the box. Back up the release Secret.
- Agent **`ALLOW_SHELL` defaults OFF** (opt-in), matching the two-sided-consent exec design.
- **Kubernetes container stats**: raw retention cut to **14 days** (compress after 2) — no
  rollup ladder, so this bounds storage and stops the data-cap evicting host metrics; Cluster
  chart ranges capped to 7d.
- **Ingest hot path** at the 5s cadence: push interval cached (no per-push DB query), docker
  container metrics inserted in one UNNEST batch, DB pool sizes raised + env-configurable
  (`CONFIG_DB_MAX_CONNS` / `DATA_DB_MAX_CONNS`).
- Frontend: uPlot split into its own cached chunk.

## [2.3.26] — 2026-07-08

### Changed
- **Push cadence is now hub-decided and tunable** (instead of a fixed local `INTERVAL`).
  The hub returns the interval in each ingest ack and agents obey it on their next push.
  New defaults: **hosts every 5s** ("realtime" — previously effectively ~60s, which made
  the raw tier duplicate the 1-minute rollup), **Kubernetes clusters every 15s** (apiserver
  scrapes are heavier). Tune both under **Settings → Data & retention → Sampling cadence**
  (admin) — no agent redeploy needed. Backed by `GET/POST /api/admin/ingest-intervals`.

### Fixed
- **Data & retention now lists the Kubernetes tiers.** The backend already tracked
  `kube_namespace_stats` / `kube_deployment_stats` / `kube_container_stats` (size + retention),
  but the page grouped tiers by name with no Kubernetes group, so they were filtered out of
  the display. Added a "Kubernetes" group.

## [2.3.24] — 2026-07-08

### Added
- **Cluster stats on the Overview dashboard** — a Clusters tile group (clusters online,
  nodes, pods running, CPU cores used, rolled up across the selected workspaces) appears
  whenever a Kubernetes cluster is present. Clusters are no longer double-counted in the
  Hosts tiles.

## [2.3.23] — 2026-07-08

### Changed
- **Cluster pages reskinned to the design system.** The Clusters list gains an all-cluster
  roll-up strip (clusters online / nodes / pods / CPU / memory) and richer per-cluster cards
  (mini-KPI grid, Kubernetes + agent version pills, restart count). The Cluster detail page
  gains a KPI strip (CPU / memory / pods running / containers / restarts), a segmented
  group-by control (Namespace / Workload / Label), a workload Kind chip, and a
  usage-relative CPU bar on each breakdown row. Backed by a new
  `GET /api/systems/:id/kube/summary` (latest-snapshot cluster totals, incl. distinct nodes
  and namespaces).

## [2.3.22] — 2026-07-08

### Added
- **Logs page** (Settings → Logs, admin-only) — recent hub logs from an in-memory ring
  buffer (~2000 lines), with a filter box, auto-refresh, and Copy / Download, so you can
  grab logs to debug from the UI without `kubectl logs`.
- **Kubernetes server version on the Clusters list** — the cluster agent reads the
  apiserver `/version` (e.g. `v1.29.4`) and the cluster card shows it, with the Vantage
  agent version labelled separately (it was previously an unlabelled version badge).

### Changed
- Hub logs are written without ANSI colour codes (cleaner in `kubectl logs` and the new
  Logs page).

### Fixed
- **Cluster overlay charts rendered empty (500 error).** The per-group series query bound
  the time-bucket width as a text parameter (`time_bucket(text, …) does not exist`) instead
  of inlining the allowlisted constant, so CPU/memory charts on the Cluster page failed.
  Inlined it, matching the single-series query. Regression-guarded in
  `scripts/check-kube-stats.sh`.

## [2.3.20] — 2026-07-08

### Added
- **Clusters page** (`/clusters`, under Infrastructure in the nav) lists Kubernetes clusters
  separately from hosts — a `k8s-cluster` system no longer clutters Infrastructure → All.
- **Per-group overlay on the Cluster charts** — with no group focused, CPU/memory draw one
  line per namespace / workload / label (top 16 by usage, like the fleet host overlay);
  hover a line for its name, click a table row to focus a single group.
- **Namespace scope selector** on the Cluster page. Workloads are namespace-qualified so
  deployments that share a name across namespaces stay distinct (rows carry their namespace,
  and drill-down filters by namespace + workload).

### Fixed
- Cluster charts no longer stretch a sparse or empty series across the whole panel — the
  x-axis now spans the selected time window (like the host charts).

### Fixed
- **Re-enrolling a host no longer creates duplicate rows.** Systems were keyed by
  `(key_id, hostname)`, so re-adding a cluster/host with a freshly-minted enrollment key
  (the "Add system" flow mints one each time) registered every node again as a NEW row and
  left the old ones behind as offline ghosts. Systems are now identified by
  `(workspace_id, hostname)` — a re-enroll updates the existing row and its owning key
  follows the latest report. Migration `config/0028` collapses existing duplicates (keeps
  the most-recently-seen row per host).

## [2.3.18] — 2026-07-08

### Changed
- **`/pub/agent.yaml` now installs full Kubernetes coverage in one manifest** — both the
  per-node DaemonSet (host metrics) **and** the one-per-cluster collector Deployment
  (`AGENT_KIND=k8s-cluster`: namespace / deployment / pod / per-container CPU-RAM + labels,
  with the ServiceAccount + ClusterRole it needs). A single
  `kubectl apply -f "<hub>/pub/agent.yaml?key=…&cluster=…"` now yields the Cluster page's
  deployment/pod stats — previously it deployed only the node DaemonSet, so the Cluster
  view stayed empty until the separate `deploy/k8s/cluster-agent.yaml` was applied by hand.

## [2.3.17] — 2026-07-08

### Fixed
- **Hub self-update on Kubernetes was broken by the workspace rename.** The rename sweep
  wrongly renamed the pod's ServiceAccount `namespace` file and the apiserver path segment
  to `workspace(s)` (`/var/run/secrets/…/workspace`, `/apis/apps/v1/workspaces/…`), so the
  auto-update rollout patch always failed — and with `HUB_DEPLOYMENT_NAME` set it never fell
  back either, so it was stuck. Restored the real Kubernetes names; the `:auto-update`
  channel rolls the Deployment again.

## [2.3.16] — 2026-07-08

### Fixed
- **Opening a Kubernetes cluster from Infrastructure now reaches the Cluster page.**
  A cluster is a system of kind `k8s-cluster`; the list linked it like a plain host
  (`?type=k8s-cluster`) and the redirect only matched `k8s`, so it fell through to an
  empty host view. The row now links straight to `/cluster/:id` and is labelled "Cluster".

## [2.3.15] — 2026-07-08

### Changed
- **k8s cluster-agent RBAC** (`deploy/k8s/cluster-agent.yaml`) now also grants read on
  `replicasets` (to resolve pod → ReplicaSet → Deployment) and `metrics.k8s.io/pods`
  (per-container CPU/memory). Re-apply the manifest when upgrading the cluster agent.

### Fixed
- The cluster agent degrades gracefully when it lacks `replicasets` RBAC (e.g. the agent
  is upgraded before the ClusterRole): it falls back to showing the ReplicaSet as the
  workload instead of failing the whole snapshot. metrics-server was already optional.

## [2.3.14] — 2026-07-08

### Added
- **Kubernetes cluster monitoring — CPU/memory per container, aggregated on read.**
  The cluster agent now also queries metrics-server (`metrics.k8s.io`) and reports one
  row **per container** with full pod metadata (namespace, node, phase, owning workload
  resolved pod → ReplicaSet → Deployment, restart count, and all pod labels). The hub
  stores these in a new `kube_container_stats` hypertable and **aggregates on read**, so
  a new **Cluster** page (`/cluster/:id`) can break usage down by **namespace, workload,
  or any label**, chart CPU/memory over time for the whole cluster or a selected group,
  and drill down to individual pods/containers. Usage reads 0 (metadata still collected)
  on clusters without metrics-server.

## [2.3.13] — 2026-07-08

### Fixed
- **Upgrades no longer break on existing databases.** The 2.3.12 "namespace → workspace"
  rename rewrote already-applied migrations in place, so a hub with a pre-existing config
  database refused to start (`migration 1 was previously applied but has been modified`).
  Migrations `0001`–`0017` are restored to their original form (checksums match again) and
  the rename now ships as a new forward migration (`config/0027`), so both fresh and
  existing databases converge on the workspace schema with no manual intervention.

## [2.3.12] — 2026-07-08

### Added
- **Docker Compose auto-update (opt-in)** — a Watchtower service (behind the `autoupdate`
  profile) that recreates the hub/agent containers when their image tag updates.
- **Memory breakdown + Swap charts on the host page** — the agent now reports the Linux
  `free`-style memory split (available / buffers / cached / free) from `/proc/meminfo`, and
  the node detail view adds a "Memory breakdown" chart and a "Swap" chart (shown when the
  host has swap). Existing "Memory used %" is unchanged.
- **Kubernetes cluster stats (agent)** — a new cluster-scoped agent collector queries the
  kube-apiserver (read-only, in-cluster ServiceAccount) and pushes per-namespace and
  per-deployment stats (pod phases, restarts, replica health) to the hub, which stores them
  as TimescaleDB hypertables. Cluster dashboards land in a later release.

### Changed
- **"Namespace" RBAC concept renamed to "Workspace"** across the UI and JSON API — the
  workspace selector, membership roles, and status-page scoping now read "workspace".
- **Alerts & notify** — search and New moved into a left toolbar, matching the
  Infrastructure/Services layout.
- **Services "Down" view rebuilt** — shows an all-clear banner with 30-day stats when
  nothing is down, or a Down-now table plus recent downtime otherwise.

### Fixed
- About page no longer scrolls a short changelog inside a tiny box (cap raised to 70vh).
- Auto-update degrades gracefully on raw k8s manifests: when the pod lacks the rollout
  RBAC (`HUB_DEPLOYMENT_NAME` + ServiceAccount), it falls back to an in-place restart
  instead of silently not updating.
- Byte-unit chart Y-axis labels (e.g. "10.5 M/s") are no longer clipped (wider gutter).
- Config-stats query no longer mangled by the workspace rename.

## [2.3.11] — 2026-06-30

### Added
- **Configurable cleanup for the config database's log tables** — Data & retention now
  lets admins set how long the growing log tables are kept (defaults: SSH session
  transcripts 30 days, alert events 365, shell sessions 365, login sessions 14); a
  background job prunes older rows. Each config table also shows what it's for.

### Changed
- **Data & retention** now shows both databases laid out in balanced two-column tables;
  config-DB tables report exact row counts (was a planner estimate that read 0 for
  rarely-written tables) and a one-line purpose for each.
- Hub-wide settings moved from one-column-per-setting to a key→value `settings` table, so
  adding a setting no longer needs a schema migration (existing settings migrated in place).

## [2.3.10] — 2026-06-30

### Added
- **Data & retention now covers both databases** — the page shows the time-series
  database (TimescaleDB) and the configuration database (PostgreSQL) side by side, each
  with its size and per-table breakdown.
- **Storage cap for the time-series database** — set a size ceiling and, optionally, let
  the hub auto-evict the oldest data when usage goes over it (off by default; drops the
  oldest time chunks first across every tier). Default ceiling 10 GB.

### Changed
- **Service Uptime and Trend now reflect the last 24 hours** — the Uptime column header
  reads "Uptime 24h" and the trend sparkline shows one bar per hour over the past day.
- **Zero-downtime auto-update** — when a new image is published the hub now triggers a
  rolling redeploy of itself (new pod up and ready before the old one drains) instead of
  exiting in place, which used to cause a brief 503 on every update.
- **Status tiles filter by status** — clicking Down / Critical / Warning on the Overview
  now opens the host list filtered to just that status; the page was renamed from
  "Needs attention" to "Issues".
- **New / Edit service form redesigned** — a single centred column grouped into Basics /
  Schedule / HTTP options / Meta sections, with Name as the headline field.
- **Tidier, calmer layouts** — page width is capped on very wide screens; the Services
  summary is a slim figure strip; the recent-events panel fills the available height with
  its own scroll and a pinned pager; dropdowns now show their full list instead of
  clipping at ~7 rows; the Services and Infrastructure search boxes match and the Add
  button sits beside them.
- **Distinct sidebar icons** — every menu item now has its own meaningful icon.
- Hand-built tables across Infrastructure, Backup, Audit, SSH keys, Data & retention and
  API tokens now use the standard table-header style; machine identifiers are monospaced.
- The SSH console terminal re-themes instantly when you toggle light/dark.

### Fixed
- **Passkeys work with no extra configuration** — the relying party is derived from the
  page's own address, so passkeys register and sign in on whatever domain serves the hub
  without setting `WEBAUTHN_RP_ID` / `WEBAUTHN_ORIGIN` (those remain optional overrides).

## [2.3.9] — 2026-06-29

### Changed
- **Login prioritises passkeys** — when you have a passkey registered and the browser
  supports it, sign-in prompts the passkey automatically; the authenticator code and
  button remain as a fallback.
- **UI synced to the design system** — Inter is now the interface font and JetBrains
  Mono is reserved for data (numbers, identifiers, timestamps, logs). Status colours use
  semantic tokens so they flip correctly with the light/dark theme, and light-theme text
  contrast is improved. No layout or spacing changes.
- **Overview tidy-up** — slightly larger tile labels, and the Security tile now shares a
  row with the admin system stats ("Account & system") instead of sitting alone on a
  near-empty row.

### Fixed
- Clearer error when a passkey fails to register because `WEBAUTHN_RP_ID` /
  `WEBAUTHN_ORIGIN` don't match the page's domain — it now tells you exactly what to set.
- `PUBLIC_URL` is **auto-detected** from the incoming request (`X-Forwarded-Proto`/`Host`)
  when unset, so the exposure self-check works behind a reverse proxy without manual
  config. The relevant env vars are now wired into Docker Compose and the Helm chart.

## [2.3.8] — 2026-06-29

### Added
- **Overview redesigned** as a single, uniform grid of clickable status tiles — Hosts
  (total/up · down · critical · warning), Services (total/up · down · avg uptime),
  Operations (alerts firing · events 24h · agent updates · backup) and Security
  (two-factor) plus, for admins, a System row (database size · workspaces · members).
  Each tile links to its page, **turns green when healthy** and red/amber when it needs
  attention. The scattered event feed / incident list / capacity charts are gone.
- **Public-exposure self-check** (**Settings → Security**, admin) — the hub probes its own
  `PUBLIC_URL` at an unauthenticated marker outside `/pub`; if it's reachable with no auth
  gate it warns you to front the hub with nginx basic-auth / Cloudflare Zero Trust (allowing
  `/pub/*` through) and links the docs.

### Docs
- README gains a full **environment-variable reference** (hub + agent) and a consolidated
  **Security** section; new [docs/exposure.md](docs/exposure.md) covers gating a public hub.

## [2.3.7] — 2026-06-29

### Security
- **Login brute-force throttle.** After 5 failed attempts an account is locked out for an
  escalating cooldown (HTTP 429) — this covers password *and* TOTP / backup-code guessing,
  so 2FA can't be brute-forced online. Cleared on a successful sign-in.
- **TOTP codes are single-use within their time window** — a code (or backup code) accepted
  once can't be replayed.
- **Email (SMTP) notify channels go through the SSRF guard** like every other channel, so a
  channel can't be pointed at loopback/link-local/internal hosts to probe the network.

### Fixed
- **Backups now include PATs, SSH keys and passkeys** (and app settings) — restoring a backup
  no longer silently destroys API tokens, stored SSH keys and registered passkeys.
- Concurrent first-time console step-ups can no longer race and orphan a user's SSH keys.

## [2.3.6] — 2026-06-29

### Added
- **Two-factor authentication.** Opt-in from **Settings → Security**:
  - **Authenticator app (TOTP)** — scan a QR (or enter the setup key) with Google
    Authenticator / 1Password / Authy; sign-in then asks for a 6-digit code. One-time
    **backup codes** are issued for recovery.
  - **Passkeys (WebAuthn)** — register Touch ID / Windows Hello / a security key and
    assert it at sign-in. Add/remove multiple passkeys.
  - Sign-in offers a passkey and/or a code; either satisfies the second factor.

### Changed
- **Settings → Security** is now a focused single-open accordion (Password, Two-factor,
  Passkeys, SSH keys), full-width.
- The **Services** page mirrors Infrastructure: overview KPIs first, then a toolbar with
  search on the left and **Add service** on the right.
- The **login page** shows the brand mark and explains *why* a sign-in failed (API
  unreachable, timeout, 5xx, plus the server's message) — it's an internal console.
- Long, time-growing lists are capped + scroll + paginated (recent events, alert events,
  service down-history); the **Audit** table is more compact and no longer overflows.

### Security / Fixed
- The **SSH console** warns before you close the tab or navigate away while a session is
  live, and no longer falsely shows "Shell is disabled". A reachable host over a critical
  threshold reads as **Critical** (not **Down**, which now means unreachable).
- A long-lived browser tab is told when a newer build is deployed (reload banner).

## [2.3.5] — 2026-06-29

### Security
- **SSH private keys are now envelope-encrypted.** Each user has one master key that
  seals their keys; it's wrapped inner by their password and outer by an application
  secret `EXEC_APP_SECRET` (env/KMS, never in the DB). A database leak alone can't
  unwrap anything, changing a password no longer orphans keys, and the app secret is
  rotatable without any passwords (`vantage-hub rotate-app-secret`). See the README.
- **Change your own password** from the new **Settings → Security** page — your SSH
  keys keep working (they're re-secured under the new password). Two-factor auth is
  on the way (the TOTP verification core has landed).

### Fixed
- **The SSH console no longer says "Shell is disabled for this host."** The leftover
  per-host enable/disable flag is gone — every host is SSH-capable, gated only by your
  workspace `can_exec` permission and a live agent tunnel.

### Changed
- A reachable host that's over a **critical** threshold (e.g. disk 93%) now reads as
  **Critical** (orange), not **Down** — "Down" is reserved for hosts that are actually
  unreachable.
- New **Settings → Security** page; the account menu links to it instead of a modal.
- Every sidebar submenu item now has an icon. The host's SSH port moved into a small
  gear (rarely changed). Service **Down history** is capped at ~2/3 of the screen, with
  scroll and pagination.
- Open a long-lived tab through a deploy and a **"new version available — Reload"**
  banner now appears instead of silently running stale code.

## [2.3.4] — 2026-06-29

### Changed
- **The SSH console now opens in a new browser tab and lives inside the app frame**
  (the sidebar and header stay visible) instead of taking over the whole screen, so
  you can keep a dashboard open in the original tab while you work in the terminal.
- **The terminal opens at its real, fitted size and tracks live resizes**, so `htop`,
  `top`, and other full-screen TUIs fill the whole window instead of a cramped 80×24 box.
- **Open a console straight from the host page** — an "SSH" button now sits next to the
  host's Up/Down status (shown when you have shell access and the agent's tunnel is live).
- **Dropped the per-host enable/disable shell toggle** — the shell is always available;
  the host's Shell card now just shows the SSH port and tunnel status.

### Fixed
- The version badge in the header is green when you're on the latest release (and amber
  when an update is out), instead of a plain grey pill.

## [2.3.3] — 2026-06-29

### Fixed
- **Hosts no longer flap down→up.** The "down" threshold sat too close to the agent's
  60s push interval (and 2.3.2 had dropped it to 15s, which marked healthy hosts offline
  most of the time). It's now 120s — a full interval of headroom, so a host never grazes
  the boundary just before its next push.

## [2.3.2] — 2026-06-29

### Fixed
- **Shell tunnel now works with an `http://` HUB_URL behind TLS.** The agent followed the
  http→https redirect for metrics but not for the shell tunnel, which looped on
  "301 Moved Permanently"; it now upgrades `ws→wss` on the redirect.
- The host console header showed the host's UUID — it now shows the real name.
- The SSH-user / key-name fields no longer get auto-filled with your account email.

### Added / Changed
- **Shell is enabled by default on the agent** (set `ALLOW_SHELL=0` to opt out), so an
  upgraded agent opens the tunnel without a config change.
- **SSH keys accept any standard format** (OpenSSH, PEM RSA, PKCS#8), encrypted or not —
  with an optional key passphrase. Uploading a key file no longer displays its contents,
  and add-key errors now say exactly what's wrong.
- A host is marked **down only after 15s** of silence (brief blips no longer flip it).
- Refined Overview (summary + capacity up top, paged events below), the unified header
  (compact ⌘K, lighter borders), and detail-page breadcrumbs.

## [2.3.1] — 2026-06-29

### Fixed
- The header no longer appears empty on pages that show their own hero (e.g. **Fleet**) —
  the top bar always names the current page now (every route provides a title fallback).

## [2.3.0] — 2026-06-29

### Changed
- **Unified top bar.** The workspace switcher and your account menu moved up from the
  sidebar into a single 56px header — alongside a global search (⌘K), alerts, theme
  toggle, version, and avatar. The sidebar is now just brand + navigation. Picking
  workspaces works exactly as before (`?ws=` in the URL).
- **Redesigned Services.** The list gains a health KPI strip and a severity-aware table
  (down/degraded rows washed) with uptime, latency, and a trend sparkline per check,
  plus a related live events feed. A service's detail page leads with a status hero and
  per-window uptime/latency KPIs, with its checks, history, and event log in clean cards.

## [2.2.0] — 2026-06-29

### Added
- **New Overview dashboard** — an attention-first landing: open incidents lead, then a
  health KPI strip, with the fleet CPU trend demoted to the bottom.
- **Fleet war-room** (`Fleet`) — every host & service at a glance: a workspace-grouped
  health heatmap, services with uptime, live incidents with inline SSH/Exec, and top-load.
- **Fleet metrics** (`Metrics`) — small-multiples across the fleet (CPU / Memory / Disk /
  Network), one line per host; click a host to isolate its line across every panel, with
  1h/6h/24h/7d ranges.
- **SSH key library** — manage your own SSH keys under **Settings → SSH keys**; they're
  encrypted with your account password and reusable across hosts.

### Changed
- **Opening a console now lets you choose how to authenticate** — your SSH user with a
  host password, or a key from your library. SSH keys moved from per-host credentials to
  your account (one library, used everywhere).
- **Refreshed interface** — a new icon set, a tidier sidebar + 50px header, and
  severity-aware host tables (row washes + a left rail, utilisation bars coloured by
  threshold, and inline per-row operate actions).

## [2.1.1] — 2026-06-28

### Added
- **Grant shell access to members from the UI.** In the member editor, each workspace
  where someone is an **owner** now has a **Shell access** toggle that grants/revokes
  the console capability (previously only system admins could open a shell). A `shell`
  chip marks members who have it.

### Fixed
- The member **reset-password** form now enforces the same strong policy as everywhere
  else (12+ characters, mixed) instead of the old 6-character minimum, and its generator
  produces a compliant password.

## [2.1.0] — 2026-06-28

### Added
- **Interactive SSH console (shell into a host from the browser).** Open a real
  terminal to a monitored host, routed through the agent — no inbound access to the
  host required. Security-first: it's **off by default** and opt-in on both sides (the
  agent must run with `ALLOW_SHELL=1` **and** an owner enables shell on the host).
  Opening a shell needs a dedicated **exec** capability (separate from "edit config")
  plus a **step-up password**. **Each person uses their own SSH key and their own
  account on the host** — the hub only stores your key for you, **encrypted with your
  own password** (no server master key; it can't be read without you). Every session is
  recorded to an immutable audit trail (on-screen output, never your keystrokes, so
  typed passwords aren't captured). `sudo` works as your host account allows. _(Live
  terminal resize and the audit-viewer UI are follow-ups.)_
- **Auto-update is an explicit opt-in.** The Helm charts (hub + agent) take an
  `autoUpdate` flag (default `false` = pinned/manual); `true` switches to the
  `:auto-update` image and sets `AUTO_UPDATE=1`. The **Add System → Kubernetes** flow
  has an **Auto-update** toggle that adds `?autoupdate=1` to the rendered DaemonSet
  manifest. Not everyone wants auto-update, so it's off unless chosen.

### Changed
- **Stronger password policy.** New and changed passwords must be 12–128 characters,
  mix at least three of {lowercase, uppercase, digit, symbol}, and avoid common or
  predictable choices (was: a 6-character minimum). Existing sign-ins are unaffected;
  the member forms show live guidance and the password generator meets the policy.

### Fixed
- About page: when running a pre-release build ahead of the latest GitHub release it
  now shows "Running a pre-release (vX) — ahead of …" instead of wrongly claiming
  "you're on the latest (older-tag)". Build sha is displayed short.

## [2.0.3] — 2026-06-28

### Added
- **Opt-in auto-update for Kubernetes** via a new rolling image tag **`:auto-update`**
  (the "auto" release channel). The hub advertises its build id in every `IngestAck`;
  an agent running `:auto-update` under k8s (`imagePullPolicy: Always`) that sees a
  newer hub build waits a per-host jitter, then exits so k8s re-pulls the new image.
  No binary download — the update is a normal registry pull (no new RCE surface).
  `:main` and pinned `:X.Y.Z` never self-update; `AUTO_UPDATE=0` is a kill switch.
  The **hub** on `:auto-update` also self-updates: it polls ghcr for the rolling
  tag's digest and exits when it changes (k8s re-pulls), so the whole stack stays
  current from one push — agents then follow the hub's new build id. CI always
  rebuilds both hub and agent for the `auto` channel so their build ids never skew.
- The agent now sends a branded `User-Agent: vantage-agent/<version>` when pushing.

## [2.0.2] — 2026-06-28

### Security
- **Monitor credentials no longer leak to viewers.** The monitor list/detail
  endpoints now redact secret `config` (auth headers like `Authorization`/`Cookie`,
  basic-auth/bearer credentials, Redis password) and mask the password in DB
  connection-string `target`s for anyone who isn't an editor of the monitor's
  workspace. (Previously only `push_token` was stripped, so read-only members could
  read stored credentials.)
- **SSRF egress guard on all outbound requests.** Service probes, notification
  webhooks, and the S3 backup endpoint resolve the target and reject loopback,
  link-local / cloud-metadata (`169.254.169.254`), CGNAT, and other reserved
  addresses — including IPv4-mapped forms and redirect hops — before connecting.
  This closes a read-SSRF where an editor could point an HTTP monitor at the cloud
  metadata endpoint and read the response back via the debug view. Private
  (RFC1918/ULA) targets stay allowed so internal monitoring works; set
  `EGRESS_POLICY=strict` to block those too.
- **Agent enrollment keys masked for viewers.** The workspace key list only shows
  the full `x-api-key` to editors; viewers see a short non-usable preview.
- **Session cookie now sets the `Secure` flag** (set `INSECURE_COOKIES=1` to keep
  plain-http local dev working).

### Ops
- Image builds retry transient crate downloads (`CARGO_NET_RETRY=10`) — a flaky
  `curl failed` while fetching a crate had failed one image job.

## [2.0.1] — 2026-06-27

### Changed
- **Internal: modularized the codebase — no functional changes.** Split the largest
  files into per-concern modules so features are easier to add / remove / upgrade:
  the hub (`notify`, `api/alerting`, `web/systems`, `web/monitors`, `probe`, `backup`),
  the agent (`collect` / `push`), and the five largest Vue pages (into presentational
  components plus a `hostFilter` lib). Public APIs, behavior, and the UI are unchanged.
  Removed dead HTMX/SSR leftovers. Added a priority-ordered "Guiding principles"
  section (security-first, lightweight, modular) to the contributor docs.

## [2.0.0] — 2026-06-27

**Vantage** — the project formerly known as "Last Monitor". This is a clean,
**incompatible** rebrand: there is no in-place upgrade from 1.x. Deploy fresh.

### Changed
- **Renamed everything to "Vantage".** Display name, repo, Rust crates/binaries
  (`vantage-hub`, `vantage-agent`), Docker images
  (`ghcr.io/the-last-devops/vantage-hub` / `vantage-agent`), Helm charts, Kubernetes
  resources, and the databases (`vantage_config`, `vantage_data`). No abbreviations.
- **New logo** — a summit `^` next to a terminal cursor: a vantage point you watch
  from and operate from.
- Positioned as a **centralized DevOps control plane** — manage and watch servers,
  clusters, services, and cloud; monitor, alert, and operate from one place.

### Breaking
- Image names, database names, and Kubernetes resource names all changed from the
  `last-monitor` / `lastmon` / `last-*` scheme. Existing 1.x deployments must be
  **recreated** with the new names (no data migration path is provided).

### Removed
- Dead server-rendered (HTMX) assets left over from the earlier SPA migration.

## [1.7.3] — 2026-06-27

### Changed
- **Switching pages is now instant.** Every list page used to re-show its loading
  spinner and re-fetch from scratch on each visit; pages now paint the last-known
  data immediately and refresh in the background, so navigating between Systems,
  Alerts, Monitors, Notifications, Members, Workspaces, Events, Audit, API tokens,
  and Data retention no longer flashes a spinner. The spinner appears only on a
  genuine first load or the first time you view a new workspace selection.

### Fixed
- **Cached data can't silently go stale.** Pages re-validate when the browser tab
  regains focus or the network reconnects, and never display a snapshot older than
  60 seconds without refreshing — so a long-open page won't show outdated values.
  Cached data is also cleared on logout.

## [1.7.2] — 2026-06-26

### Changed
- **Alert notifications are now properly formatted** — a title plus Type / Workspace /
  Condition / Detail / When, rendered natively per channel (Discord embed, Slack &
  Mattermost colored attachment, Telegram HTML, webhook structured JSON, email HTML,
  Matrix formatted) instead of a single terse line.
- **Confirmations use an in-app themed dialog** (Esc/Enter/click-outside, red for
  destructive actions) instead of the browser's plain `confirm()` box.
- The **Recent events** feed is more compact (it's secondary on the Services page).
- The README now shows an **architecture diagram**, and tooltips wrap long content.

### Fixed
- The alert rule **on/off toggle** now takes effect (it was flipping a table-row copy
  instead of the underlying rule).

### Ops
- Added `scripts/disk-cleanup.sh` (reclaim `target/` + Docker build cache, never
  volumes) with a weekly-cron snippet, documented in CLAUDE.md.

## [1.7.1] — 2026-06-26

### Added
- **Agent auto-upgrades http→https.** If `HUB_URL` is `http://` but the hub sits
  behind TLS and redirects, the agent now retries over https automatically — but
  only when the redirect stays on the **same host**, so it never follows elsewhere
  and can't leak its enrollment token. (Fixes k8s agents stuck on a 301.)
- **Brand: a real logo** (uptime-pulse mark) for the favicon, GitHub avatar, and a
  README banner. The favicon is now fixed (the sidebar logo still cycles hue).
- Lots more unit tests (validators, RBAC roles, secret redaction, the agent's
  redirect-upgrade guard).

### Changed
- **Services is now a sortable table** with bulk actions, and its create/edit form
  moved to a full page (matching alert rules & channels). An alert rule's **source
  is now editable** (re-targets in place). Workspace members are added from a
  **picker of existing users** instead of a free-text email box.
- Service rows show the **time window** their uptime/history covers; the alert-rule
  editor shows each channel's provider icon.
- Unified the page header (breadcrumb/title in one fixed-height bar; the sidebar
  highlights the right item on detail pages); bolder nav in the light theme.

### Fixed
- A brand-new alert rule that's healthy no longer shows **"Pending" forever** — its
  state is now recorded on the first evaluation.
- **CI/release only rebuild the image whose code changed**; an unchanged component
  is re-tagged from the previous release instead of rebuilt.

## [1.7.0] — 2026-06-26

### Added
- **Workspace-wide alert rules.** One rule can watch **all services** or **all hosts** in a
  workspace (new hosts/services are covered automatically) — no more editing a rule per target.
- **Cross-linking everywhere.** A service or host detail page lists the **alert rules** covering
  it; a notify channel's page shows the **rules that use it** and the **services/hosts it reaches**.
- **Test a channel before saving it** — send a test from the unsaved config while creating or
  editing, instead of having to save first.
- **Audit log filters, pagination, and retention.** Filter by user/endpoint/object, HTTP method,
  and result (success / client / server); page through history; and set how long the log is kept
  (admin), with old rows pruned automatically.

### Changed
- **Rancher-style clarity pass.** Higher-contrast light theme, and the list pages
  (**Services, Alert rules, Notify channels, Members**) are now sortable, filterable tables with
  status pills and bulk actions (select rows → enable/disable/delete). Bulk buttons stay visible
  (disabled until you select) so the actions are discoverable.
- **Workspaces redesigned** into a card grid; each workspace has a detail page to manage its
  **members**, see its **attached alert rules**, and tuck the "Needs attention" thresholds away.
- **Alert rules, channels, and services now edit on a full page** (no more modal); a service's
  create/edit form moved out of the list into its own page.
- **Themed tooltips and dropdowns** replace the slow native `title` hover and the unstyled
  `<select>`, matching the app in both themes.
- The page **breadcrumb moved into the header bar** (saves a row), and the sidebar now highlights
  the correct item when you're on a detail/editor page.

## [1.6.0] — 2026-06-25

### Added
- **Programmatic API access tokens (PAT).** Mint tokens under **Settings › API tokens**
  (shown once, revocable, optional expiry) and call the API with
  `Authorization: Bearer <token>`. A token acts as its user and inherits that user's
  RBAC — scope it by issuing it to a limited service-account user.
- **Embedded MCP server** at `POST /mcp` (JSON-RPC 2.0), authenticated by a PAT, so AI
  assistants (Claude, etc.) can read and operate the monitor. Tools: `list_systems`,
  `list_services`, `alerts_firing`, `recent_events` (read, scoped to your workspaces) and
  `run_service_check`, `toggle_alert_rule` (write, require editor of the target's workspace).

## [1.5.5] — 2026-06-25

### Added
- A newly created service is **probed immediately**, so its status (and any alert on
  it) shows at once instead of waiting for the next scheduler cycle.
- Viewing a notify channel lists the **alert rules that use it** (with their workspace
  and enabled state) — click one to jump to the rule.
- Workspace-scoped data now **shows its workspace**: alert rules, the events feed, and
  the services list are each labelled with the workspace they belong to.

### Changed
- **Graceful shutdown** — the hub drains in-flight requests and the agent stops cleanly
  on SIGTERM / Ctrl-C (Docker/k8s can stop them within the grace period).
- Click anywhere on a rule or channel card to open it (action buttons excepted).

### Fixed
- Toggling an alert rule no longer looked like it toggled a *different* rule — the list
  now keeps a stable order instead of re-sorting on every change.
- The Rules list no longer renders under the loader and jumps up when loading finishes.
- **Mobile**: the Services two-pane layout no longer overflows the screen (it stacks),
  and the sidebar's workspace selector + logout are no longer hidden by the browser bar.

## [1.5.4] — 2026-06-25

### Security
- Channel secrets (tokens, passwords, webhook URLs) are masked for anyone who
  can't edit the channel; only editors of the channel's workspace see them.
- Push-monitor tokens are no longer returned to viewers — shown only to editors
  on the monitor detail page (the token is a write credential).
- Credential-bearing request headers (Authorization / Cookie / API-key) are
  redacted in the monitor debug view.

### Added
- **Notify channels are a shared resource**: every workspace can see and use any
  channel in its alert rules; only an editor of a channel's own workspace can
  edit or delete it. New `GET /api/channels`.
- Click a rule or channel card to view it (read-only when you lack edit rights).

### Changed
- Alert **Rules** and **Events** now span all selected workspaces — previously the
  list silently collapsed to a single workspace when "all" or several were picked.

### Fixed
- Mobile: the workspace selector and logout were pushed below the browser toolbar
  in the sidebar (now uses dynamic viewport height).

## [1.5.3] — 2026-06-25

### Added
- **Discord** notify channels can post into a specific **thread** — a new optional
  "Thread ID" field on the Discord channel form.

### Fixed
- **Services** now respects the sidebar workspace filter — the service list, the
  Up/Down/Paused/Total stats, and the Recent-events feed all scope to the selected
  workspace(s), matching Infrastructure (previously Services ignored the filter).

## [1.5.2] — 2026-06-25

### Added
- **Members** redesign — search + role filter, an *Add member* dialog and an edit
  slide-over, per-workspace access shown as named role chips, and a clearer legend
  distinguishing system roles from workspace roles.
- **Services › Recent events** now shows a message on recovery ("Recovered") and a
  **Duration** column — how long each state lasted, with the latest marked "ongoing".

### Changed
- The Services uptime/heartbeat bar now spans the full width of each card.

### Fixed
- **Input validation across the API.** Every create/edit now rejects junk server-side:
  malformed emails (e.g. with spaces), blank or over-long names (channels, monitors,
  systems), and invalid status-page slugs can no longer be saved.

## [1.5.1] — 2026-06-25

### Changed
- **Services**: the "Add monitor" button and related labels now read **"service"**
  (Add service / New service / Edit service / "No services yet"), matching the nav.
- Releases now ship with curated notes from this `CHANGELOG.md`.

### Added
- The sidebar logo and **"Last Monitor"** name now link to the home page.

## [1.5.0] — 2026-06-25

### Added
- **Multi-channel alerts** — one rule can fan out to several notify channels.
  17 providers: Telegram, Slack, Discord, Mattermost, Teams, Google Chat, Matrix,
  ntfy, Pushover, Gotify, Bark, PagerDuty, Opsgenie, Twilio SMS, SMTP email,
  generic webhook, and Apprise — each with a data-driven config form and a one-click test.
- **Re-notify cadence** for a still-firing alert (configurable; replaces the old fixed cooldown).
- **Alert › Events** — an incident history feed.
- **Scheduled (cron) backups to S3.**
- **Version badge** in the top bar (green = up to date, amber = a newer release is out),
  linking to the About page.

### Changed
- **Alerts UI overhaul** — live firing state, history, and inline toggle/test/edit.
- **Notify channels** reworked — test button and inline edit; email folded into the SMTP provider.
- **Loading UX** — pages are eager-loaded so navigation never flashes a blank/black screen,
  and a centered spinner with a minimum display time replaces the old top-left "Loading…".
- **Audit log is human-readable** — shows the action and the affected object's name
  (e.g. *Delete System* · *Kien's discord*) instead of a raw API path. The object name is
  resolved server-side and never includes config or secrets.

### Fixed
- The Systems bulk-delete now asks for confirmation before removing hosts.

## [1.4.0] — 2026-06-24

### Added
- 1m / 5m / 15m / 1h downsampling ladder with AWS-style long time ranges.
- Uptime-Kuma-style uptime views — gap-filled charts, down history, mini status bars, events feed.

### Changed
- Services split into a two-pane (list + detail) layout.
- Default monitor retries lowered to 1.

### Fixed
- Services table edit/delete buttons no longer clipped behind a long push URL.
- Service-detail breadcrumb order; parent menu stays active on detail pages.

## [1.3.1] — 2026-06-23

### Changed
- Much slimmer agent — static musl on `scratch` (~3 MB).

## [1.3.0] — 2026-06-23

### Added
- Backup / restore (download & upload, S3-compatible).
- Service detail page with uptime history (click a name to open); workspace column.
- Hour-based raw retention plus container rollup tiers.

## [1.2.1] — 2026-06-23

### Added
- Push monitor endpoint returns a JSON ack (optional status / msg / ping).
- Audit log (middleware records mutating API calls) and `/api/about` build metadata.
- Collapsible sidebar (Infrastructure / Services / Alert / Settings) with Audit, About, and a Down filter.

### Fixed
- Push token is server-owned (never sent from the client) and preserved across edits.

## [1.2.0] — 2026-06-23

### Added
- Many monitor kinds: PostgreSQL, MySQL, MongoDB, Redis, RabbitMQ, DNS, TLS-cert-expiry, and Push (passive).
- "Needs attention" triage view with per-workspace alert thresholds.
- System-level RBAC roles and a Members management UI.
- Workspaces management page.

### Changed
- Nav renamed Systems → Infrastructure and Monitors → Services.
- Machine endpoints moved under `/pub` (one Cloudflare Access bypass covers ingest/install/manifest).
- Full-width content on all pages; darker secondary text for WCAG-AA contrast.

## [1.1.0] — 2026-06-22

### Added
- Embedded **Vue SPA** (replaces the original SSR + HTMX UI).
- Interactive uPlot charts — drag-to-zoom, synced cursor, live polling, gap-aware lines.
- Fleet overview, per-core CPU + load average, container and k8s fleet views.
- Teal design identity with an animated logo / favicon.

### Changed
- Filter mini-language with URL state; workspace-aware fleet view.

## [1.0.0] — 2026-06-20

- Initial release: self-hosted server & service monitoring — a push-based host-metrics
  agent, Uptime-Kuma-style service checks, and alerting, with multi-user workspace-scoped
  RBAC and public status pages.

[Unreleased]: https://github.com/The-Last-Devops/last-monitor/compare/v1.7.2...HEAD
[1.7.2]: https://github.com/The-Last-Devops/last-monitor/compare/v1.7.1...v1.7.2
[1.7.1]: https://github.com/The-Last-Devops/last-monitor/compare/v1.7.0...v1.7.1
[1.7.0]: https://github.com/The-Last-Devops/last-monitor/compare/v1.6.0...v1.7.0
[1.6.0]: https://github.com/The-Last-Devops/last-monitor/compare/v1.5.5...v1.6.0
[1.5.5]: https://github.com/The-Last-Devops/last-monitor/compare/v1.5.4...v1.5.5
[1.5.4]: https://github.com/The-Last-Devops/last-monitor/compare/v1.5.3...v1.5.4
[1.5.3]: https://github.com/The-Last-Devops/last-monitor/compare/v1.5.2...v1.5.3
[1.5.2]: https://github.com/The-Last-Devops/last-monitor/compare/v1.5.1...v1.5.2
[1.5.1]: https://github.com/The-Last-Devops/last-monitor/compare/v1.5.0...v1.5.1
[1.5.0]: https://github.com/The-Last-Devops/last-monitor/compare/v1.4.0...v1.5.0
[1.4.0]: https://github.com/The-Last-Devops/last-monitor/compare/v1.3.1...v1.4.0
[1.3.1]: https://github.com/The-Last-Devops/last-monitor/compare/v1.3.0...v1.3.1
[1.3.0]: https://github.com/The-Last-Devops/last-monitor/compare/v1.2.1...v1.3.0
[1.2.1]: https://github.com/The-Last-Devops/last-monitor/compare/v1.2.0...v1.2.1
[1.2.0]: https://github.com/The-Last-Devops/last-monitor/compare/v1.1.0...v1.2.0
[1.1.0]: https://github.com/The-Last-Devops/last-monitor/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/The-Last-Devops/last-monitor/releases/tag/v1.0.0
