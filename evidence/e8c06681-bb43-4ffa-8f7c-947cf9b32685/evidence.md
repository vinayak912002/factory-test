# Evidence pack — run e8c06681-bb43-4ffa-8f7c-947cf9b32685

> **AI-written summary (not evidence):** Commit 30ebb01e97b6668b68ea782f7f621c29d3c70bc9 is deployed on staging (deploy 2, no failed steps). Every verdict holds except requirements passing: staging deployed, 12 of 12 hidden scenarios passed (HS-01 to HS-12), all 10 stories merged with their merge gates OK (TLDR-2, 6, 9, 11, 14, 18, 21, 25, 28, 32), tests passed, traceability OK, and 0 open escalations. Requirements are not all passing: traceability has 75 rows, 74 pass and 1 has result "no AC", which is BR-27 (no AC row, no stories). Deploy 1 (commit 1fa004a99608d4ad30c62ac4ea98295935db3a6b) also succeeded, with no failed step. TLDR-32 went through one rebuild round (TLDR-32-R1) for AC-012 (wrong output), was merged, and is in the deployed commit. The facts list 41 escalations, all resolved, and no owner decisions outside them. Examples: an owner approval for the ctrlc dependency (TLDR-6/TLDR-8) and a reqwest timeout workaround (TLDR-6/TLDR-7). Test logs: 21 present, none missing; 38 files counted.

Everything below this line comes from tool output.

## Release

- Commit: `30ebb01e97b6668b68ea782f7f621c29d3c70bc9`
- Image digest: `30ebb01e97b6668b68ea782f7f621c29d3c70bc9`
- Pack SHA: `95ed12b2026b77d49922ddfb08b25278f86b931908fc70a38ab7ed1bb8b7cfca`
- Staging: deployed
- Hidden scenarios passed: True
- Stories merged: True; merge gates ok: True
- Tests passed: True; traceability ok: True
- Every requirement passing: False
- Open escalations: 0

## Traceability

| Requirement | AC | Stories | Tasks | Commits | Tests | Result | Hidden scenarios |
|---|---|---|---|---|---|---|---|
| BR-01 | AC-002 | TLDR-6 | TLDR-8 | 45e3c56a1c0b, ba79fe6f6f68, 13b166d3d505 | @AC-002 pass | pass | HS-04 pass |
| BR-02 | AC-001 | TLDR-25 | TLDR-27 | 3a8ec537a602, 268add025f37, 3f83b173d79e, f65405bcfe86, 7705ce1d4055 | @AC-001 pass | pass | — |
| BR-02 | AC-002 | TLDR-6 | TLDR-8 | 45e3c56a1c0b, ba79fe6f6f68, 13b166d3d505 | @AC-002 pass | pass | HS-04 pass |
| BR-02 | AC-003 | TLDR-11 | TLDR-13 | e7b0dd306d5c, 9d42ebf701f3 | @AC-003 pass | pass | — |
| BR-02 | AC-044 | TLDR-6 | TLDR-8 | 45e3c56a1c0b, ba79fe6f6f68, 13b166d3d505 | @AC-044 pass | pass | — |
| BR-02 | AC-049 | TLDR-28 | TLDR-31 | 2505c6a97b28 | @AC-049 pass | pass | — |
| BR-03 | AC-004 | TLDR-11 | TLDR-13 | e7b0dd306d5c, 9d42ebf701f3 | @AC-004 pass | pass | — |
| BR-04 | AC-005 | TLDR-6 | TLDR-8 | 45e3c56a1c0b, ba79fe6f6f68, 13b166d3d505 | @AC-005 pass | pass | — |
| BR-05 | AC-001 | TLDR-25 | TLDR-27 | 3a8ec537a602, 268add025f37, 3f83b173d79e, f65405bcfe86, 7705ce1d4055 | @AC-001 pass | pass | — |
| BR-05 | AC-007 | TLDR-28 | TLDR-29, TLDR-31 | 50b90608a2b3, d07dd3ba2d7d, 48fdfcc017b1, 2505c6a97b28 | @AC-007 pass, @AC-007:unit pass | pass | — |
| BR-05 | AC-009 | TLDR-28 | TLDR-30 | 05c7ff8d8028, 45cd7c2248fa | @AC-009 pass | pass | — |
| BR-05 | AC-051 | TLDR-25 | TLDR-26, TLDR-27 | ec38a75ad0b4, 63cd02db382a, 4556341884d2, 3a8ec537a602, 268add025f37, 3f83b173d79e, f65405bcfe86, 7705ce1d4055 | @AC-051 pass, @AC-051:unit pass | pass | HS-03 pass |
| BR-05 | AC-055 | TLDR-25 | TLDR-26, TLDR-27 | ec38a75ad0b4, 63cd02db382a, 4556341884d2, 3a8ec537a602, 268add025f37, 3f83b173d79e, f65405bcfe86, 7705ce1d4055 | @AC-055 pass, @AC-055:unit pass | pass | HS-05 pass |
| BR-06 | AC-001 | TLDR-25 | TLDR-27 | 3a8ec537a602, 268add025f37, 3f83b173d79e, f65405bcfe86, 7705ce1d4055 | @AC-001 pass | pass | — |
| BR-06 | AC-007 | TLDR-28 | TLDR-29, TLDR-31 | 50b90608a2b3, d07dd3ba2d7d, 48fdfcc017b1, 2505c6a97b28 | @AC-007 pass, @AC-007:unit pass | pass | — |
| BR-06 | AC-033 | TLDR-25 | TLDR-26, TLDR-27 | ec38a75ad0b4, 63cd02db382a, 4556341884d2, 3a8ec537a602, 268add025f37, 3f83b173d79e, f65405bcfe86, 7705ce1d4055 | @AC-033 pass, @AC-033:unit pass | pass | — |
| BR-06 | AC-034 | TLDR-25 | TLDR-26, TLDR-27 | ec38a75ad0b4, 63cd02db382a, 4556341884d2, 3a8ec537a602, 268add025f37, 3f83b173d79e, f65405bcfe86, 7705ce1d4055 | @AC-034 pass, @AC-034:unit pass | pass | — |
| BR-06 | AC-050 | TLDR-6 | TLDR-7, TLDR-8 | d8a6d536d4d1, bef8590f7607, 387022a797d4, 45e3c56a1c0b, ba79fe6f6f68, 13b166d3d505 | @AC-050 pass, @AC-050:unit pass | pass | HS-09 pass |
| BR-07 | AC-048 | TLDR-25 | TLDR-26, TLDR-27 | ec38a75ad0b4, 63cd02db382a, 4556341884d2, 3a8ec537a602, 268add025f37, 3f83b173d79e, f65405bcfe86, 7705ce1d4055 | @AC-048 pass, @AC-048:unit pass | pass | HS-08 pass |
| BR-07 | AC-056 | TLDR-25 | TLDR-26, TLDR-27 | ec38a75ad0b4, 63cd02db382a, 4556341884d2, 3a8ec537a602, 268add025f37, 3f83b173d79e, f65405bcfe86, 7705ce1d4055 | @AC-056 pass, @AC-056:unit pass | pass | HS-07 pass, HS-08 pass |
| BR-08 | AC-006 | TLDR-28 | TLDR-29, TLDR-31 | 50b90608a2b3, d07dd3ba2d7d, 48fdfcc017b1, 2505c6a97b28 | @AC-006 pass | pass | HS-01 pass |
| BR-08 | AC-007 | TLDR-28 | TLDR-29, TLDR-31 | 50b90608a2b3, d07dd3ba2d7d, 48fdfcc017b1, 2505c6a97b28 | @AC-007 pass, @AC-007:unit pass | pass | — |
| BR-08 | AC-049 | TLDR-28 | TLDR-31 | 2505c6a97b28 | @AC-049 pass | pass | — |
| BR-08 | AC-053 | TLDR-28 | TLDR-29, TLDR-31 | 50b90608a2b3, d07dd3ba2d7d, 48fdfcc017b1, 2505c6a97b28 | @AC-053 pass, @AC-053:unit pass | pass | HS-01 pass |
| BR-08 | AC-054 | TLDR-28 | TLDR-29, TLDR-31 | 50b90608a2b3, d07dd3ba2d7d, 48fdfcc017b1, 2505c6a97b28 | @AC-054 pass, @AC-054:unit pass | pass | HS-12 pass |
| BR-09 | AC-008 | TLDR-28 | TLDR-30 | 05c7ff8d8028, 45cd7c2248fa | @AC-008 pass | pass | — |
| BR-09 | AC-009 | TLDR-28 | TLDR-30 | 05c7ff8d8028, 45cd7c2248fa | @AC-009 pass | pass | — |
| BR-10 | AC-010 | TLDR-32 | TLDR-33 | — | @AC-010 pass | pass | — |
| BR-10 | AC-011 | TLDR-32 | TLDR-33 | — | @AC-011 pass | pass | — |
| BR-11 | AC-012 | TLDR-32 | TLDR-34, TLDR-32-R1 | f1e1048faf8f, b9ea7cdf7816 | @AC-012 pass | pass | HS-06 pass |
| BR-11 | AC-013 | TLDR-32 | TLDR-34 | — | @AC-013 pass | pass | — |
| BR-12 | AC-014 | TLDR-18 | TLDR-20 | 2f841ac05071, e4276541c4e7 | @AC-014 pass | pass | — |
| BR-12 | AC-015 | TLDR-18 | TLDR-20 | 2f841ac05071, e4276541c4e7 | @AC-015 pass | pass | — |
| BR-13 | AC-016 | TLDR-18 | TLDR-19, TLDR-20 | fb3a71938abf, d133187152ad, 314785f4a58b, 2f841ac05071, e4276541c4e7 | @AC-016 pass, @AC-016:unit pass | pass | — |
| BR-14 | AC-003 | TLDR-11 | TLDR-13 | e7b0dd306d5c, 9d42ebf701f3 | @AC-003 pass | pass | — |
| BR-14 | AC-011 | TLDR-32 | TLDR-33 | — | @AC-011 pass | pass | — |
| BR-14 | AC-017 | TLDR-11 | TLDR-12, TLDR-13 | 43c3b8031b0a, e7b0dd306d5c, 9d42ebf701f3 | @AC-017 pass, @AC-017:unit pass | pass | — |
| BR-14 | AC-018 | TLDR-11 | TLDR-12, TLDR-13 | 43c3b8031b0a, e7b0dd306d5c, 9d42ebf701f3 | @AC-018 pass, @AC-018:unit pass | pass | — |
| BR-14 | AC-043 | TLDR-2 | TLDR-4 | ab4d6b6f93e1, beac5f109f81 | @AC-043 pass | pass | — |
| BR-15 | AC-045 | TLDR-11 | TLDR-13 | e7b0dd306d5c, 9d42ebf701f3 | @AC-045 pass | pass | — |
| BR-16 | AC-019 | TLDR-11 | TLDR-12, TLDR-13 | 43c3b8031b0a, e7b0dd306d5c, 9d42ebf701f3 | @AC-019 pass, @AC-019:unit pass | pass | — |
| BR-17 | AC-046 | TLDR-11 | TLDR-13 | e7b0dd306d5c, 9d42ebf701f3 | @AC-046 pass | pass | — |
| BR-18 | AC-020 | TLDR-14 | TLDR-15, TLDR-16 | 750db916aaf8, eb69049597ae | @AC-020 pass, @AC-020:unit pass | pass | HS-02 pass |
| BR-18 | AC-021 | TLDR-14 | TLDR-15, TLDR-16 | 750db916aaf8, eb69049597ae | @AC-021 pass, @AC-021:unit pass | pass | HS-02 pass |
| BR-18 | AC-022 | TLDR-14 | TLDR-15, TLDR-16 | 750db916aaf8, eb69049597ae | @AC-022 pass, @AC-022:unit pass | pass | — |
| BR-19 | AC-020 | TLDR-14 | TLDR-15, TLDR-16 | 750db916aaf8, eb69049597ae | @AC-020 pass, @AC-020:unit pass | pass | HS-02 pass |
| BR-19 | AC-021 | TLDR-14 | TLDR-15, TLDR-16 | 750db916aaf8, eb69049597ae | @AC-021 pass, @AC-021:unit pass | pass | HS-02 pass |
| BR-20 | AC-023 | TLDR-18 | TLDR-19, TLDR-20 | fb3a71938abf, d133187152ad, 314785f4a58b, 2f841ac05071, e4276541c4e7 | @AC-023 pass, @AC-023:unit pass | pass | — |
| BR-20 | AC-024 | TLDR-21 | TLDR-22 | d13a5c8df413 | @AC-024 pass | pass | — |
| BR-20 | AC-025 | TLDR-21 | TLDR-22 | d13a5c8df413 | @AC-025 pass | pass | — |
| BR-20 | AC-047 | TLDR-18 | TLDR-20 | 2f841ac05071, e4276541c4e7 | @AC-047 pass | pass | — |
| BR-21 | AC-024 | TLDR-21 | TLDR-22 | d13a5c8df413 | @AC-024 pass | pass | — |
| BR-21 | AC-025 | TLDR-21 | TLDR-22 | d13a5c8df413 | @AC-025 pass | pass | — |
| BR-22 | AC-026 | TLDR-18 | TLDR-19, TLDR-20 | fb3a71938abf, d133187152ad, 314785f4a58b, 2f841ac05071, e4276541c4e7 | @AC-026 pass, @AC-026:unit pass | pass | — |
| BR-23 | AC-027 | TLDR-21 | TLDR-23 | ba1c01b9dbba | @AC-027 pass | pass | — |
| BR-23 | AC-028 | TLDR-21 | TLDR-23 | ba1c01b9dbba | @AC-028 pass | pass | — |
| BR-23 | AC-029 | TLDR-21 | TLDR-23 | ba1c01b9dbba | @AC-029 pass | pass | — |
| BR-23 | AC-030 | TLDR-21 | TLDR-23 | ba1c01b9dbba | @AC-030 pass | pass | — |
| BR-24 | AC-031 | TLDR-18 | TLDR-19, TLDR-20 | fb3a71938abf, d133187152ad, 314785f4a58b, 2f841ac05071, e4276541c4e7 | @AC-031 pass, @AC-031:unit pass | pass | — |
| BR-24 | AC-032 | TLDR-18 | TLDR-19, TLDR-20 | fb3a71938abf, d133187152ad, 314785f4a58b, 2f841ac05071, e4276541c4e7 | @AC-032 pass, @AC-032:unit pass | pass | — |
| BR-25 | AC-037 | TLDR-6 | TLDR-7, TLDR-8 | d8a6d536d4d1, bef8590f7607, 387022a797d4, 45e3c56a1c0b, ba79fe6f6f68, 13b166d3d505 | @AC-037 pass, @AC-037:unit pass | pass | — |
| BR-25 | AC-038 | TLDR-6 | TLDR-8 | 45e3c56a1c0b, ba79fe6f6f68, 13b166d3d505 | @AC-038 pass | pass | — |
| BR-26 | AC-035 | TLDR-6 | TLDR-7, TLDR-8 | d8a6d536d4d1, bef8590f7607, 387022a797d4, 45e3c56a1c0b, ba79fe6f6f68, 13b166d3d505 | @AC-035 pass, @AC-035:unit pass | pass | HS-10 pass |
| BR-26 | AC-036 | TLDR-6 | TLDR-8 | 45e3c56a1c0b, ba79fe6f6f68, 13b166d3d505 | @AC-036 pass | pass | — |
| BR-27 | — | — | — | — | — | no AC | — |
| BR-28 | AC-039 | TLDR-9 | TLDR-10 | 8ea7c842bffe | @AC-039 pass | pass | — |
| BR-28 | AC-040 | TLDR-9 | TLDR-10 | 8ea7c842bffe | @AC-040 pass | pass | — |
| BR-29 | AC-038 | TLDR-6 | TLDR-8 | 45e3c56a1c0b, ba79fe6f6f68, 13b166d3d505 | @AC-038 pass | pass | — |
| BR-30 | AC-041 | TLDR-2 | TLDR-4 | ab4d6b6f93e1, beac5f109f81 | @AC-041 pass | pass | — |
| BR-31 | AC-042 | TLDR-2 | TLDR-3 | 65818034524f | @AC-042 pass | pass | — |
| BR-32 | AC-051 | TLDR-25 | TLDR-26, TLDR-27 | ec38a75ad0b4, 63cd02db382a, 4556341884d2, 3a8ec537a602, 268add025f37, 3f83b173d79e, f65405bcfe86, 7705ce1d4055 | @AC-051 pass, @AC-051:unit pass | pass | HS-03 pass |
| BR-33 | AC-052 | TLDR-18 | TLDR-19, TLDR-20 | fb3a71938abf, d133187152ad, 314785f4a58b, 2f841ac05071, e4276541c4e7 | @AC-052 pass, @AC-052:unit pass | pass | HS-11 pass |
| BR-34 | AC-053 | TLDR-28 | TLDR-29, TLDR-31 | 50b90608a2b3, d07dd3ba2d7d, 48fdfcc017b1, 2505c6a97b28 | @AC-053 pass, @AC-053:unit pass | pass | HS-01 pass |
| BR-35 | AC-054 | TLDR-28 | TLDR-29, TLDR-31 | 50b90608a2b3, d07dd3ba2d7d, 48fdfcc017b1, 2505c6a97b28 | @AC-054 pass, @AC-054:unit pass | pass | HS-12 pass |
| BR-36 | AC-055 | TLDR-25 | TLDR-26, TLDR-27 | ec38a75ad0b4, 63cd02db382a, 4556341884d2, 3a8ec537a602, 268add025f37, 3f83b173d79e, f65405bcfe86, 7705ce1d4055 | @AC-055 pass, @AC-055:unit pass | pass | HS-05 pass |

## Stories

| Story | Merge commit | Review round | Gate | Tests |
|---|---|---|---|---|
| TLDR-2 | `e7038e9dc4ba01b2c403fbe2dc24534825334476` | 1 | ok | 4 of 4 passed |
| TLDR-6 | `c9e032974a15581c453c47a01ed275ede2422041` | 1 | ok | 12 of 12 passed |
| TLDR-9 | `05574de15881f8af0bd6865a60224aaa50f44154` | 1 | ok | 3 of 3 passed |
| TLDR-11 | `8c532e1f51c7c0bd9f6e6b3136094c9878b285b0` | 9 | ok | 11 of 11 passed |
| TLDR-14 | `ef69981ef45ca1a36bc578820ce027e22fc93767` | 1 | ok | 7 of 7 passed |
| TLDR-18 | `55e0ff8e8e5c8b9ffe4e15298581a03eb1e673ea` | 2 | ok | 16 of 16 passed |
| TLDR-21 | `d9a88d73bc1e198bc1c55a818da507f589acc000` | 1 | ok | 7 of 7 passed |
| TLDR-25 | `1f861e8e7bad2e6b7cc33ea0c8e242f916ca4a1e` | 2 | ok | 14 of 14 passed |
| TLDR-28 | `769010ff671121c797e79dad9acfaa69933c48f7` | 1 | ok | 11 of 11 passed |
| TLDR-32 | `30ebb01e97b6668b68ea782f7f621c29d3c70bc9` | 4 | ok | 5 of 5 passed |

## Rebuild rounds

| Story | Round | Task | Report | Failed ACs | Merge commit |
|---|---|---|---|---|---|
| TLDR-32 | 1 | TLDR-32-R1 | 1fa004a99608 | AC-012 (wrong output) | `30ebb01e97b6668b68ea782f7f621c29d3c70bc9` |

## Staging deploys

| Deploy | Status | Commit | Digest | Failed |
|---|---|---|---|---|
| 1 | deployed | `1fa004a99608` | `1fa004a99608d4ad30c62ac4ea98295935db3a6b` | — |
| 2 | deployed | `30ebb01e97b6` | `30ebb01e97b6668b68ea782f7f621c29d3c70bc9` | — |

## Hidden scenarios (report `30ebb01e97b6`)

| Scenario | Expected | Actual | Passed |
|---|---|---|---|
| HS-01 | passed | passed | True |
| HS-02 | passed | passed | True |
| HS-03 | passed | passed | True |
| HS-04 | passed | passed | True |
| HS-05 | passed | passed | True |
| HS-06 | passed | passed | True |
| HS-07 | passed | passed | True |
| HS-08 | passed | passed | True |
| HS-09 | passed | passed | True |
| HS-10 | passed | passed | True |
| HS-11 | passed | passed | True |
| HS-12 | passed | passed | True |

## Decisions

| Title | Answer | Record |
|---|---|---|
| TLDR-4: owner's answer (STUCK-POLICY) | The blocked write of src/lib.rs.new was a scratch copy outside the plan and is harmless; nothing else was blocked. Continue the task: edit src/lib.rs in place, never create scratch or backup files. | docs/decisions/ca11cc6d-8c27-52d5-91eb-c0c81e3bde2a.md |
| TLDR-7: owner's answer (STUCK-MISSING-INFO) | (1) fetch_page returns anyhow::Result<Option<Vec<u8>>>: HTTP 404 = Ok(None), a network error or timeout = Err. The design's Result<Vec<u8>> signature is a typo. (2) Config holds the design's seven fields; from_env reads their variables: TLDR_CACHE_ENABLED, TLDR_CACHE_MAX_AGE, TLDR_PAGES_SOURCE_LOCATION, TLDR_DOWNLOAD_CACHE_LOCATION, TLDR_NETWORK_ENABLED, TLDR_CERT (stored as the path given) and TLDR_ALLOW_INSECURE (true when set to 1). TLDR-7 only stores the two TLS values; ssl_context, applying TLS in PageFetcher, and the insecure-mode warning are TLDR-10's. TLDR_LANGUAGE, TLDR_PLATFORM, TLDR_COLOR_* and TLDR_OPTIONS are read by their own modules, not by Config. | docs/decisions/6b059c12-f443-47dc-82af-e4fc8ac769ab.md |
| TLDR-7: owner's answer (STUCK-CONFLICT) | The blocking ClientBuilder in the locked reqwest 0.12.28 has no read_timeout; do not change Cargo.toml. Build the client with .connect_timeout(Duration::from_secs(10)) and .timeout(None) (no client-wide limit), and give each page request in fetch_page its own .timeout(Duration::from_secs(10)) on the blocking RequestBuilder. That meets BR-25 for page fetches and leaves the later zip download free to set its own limit. | docs/decisions/3e57eb7a-6ac9-4beb-8dfe-893b7b3ac0e6.md |
| TLDR-8: owner's answer (STUCK-MISSING-INFO) | Print the Python client's message on stderr, two lines: "`<command>` documentation is not available." then "If you want to contribute it, feel free to send a pull request to: https://github.com/tldr-pages/tldr" (with <command> the hyphen-joined command name), and exit 1. The link is https://github.com/tldr-pages/tldr. | docs/decisions/fe6e37dc-7c2d-4f5b-ae3a-3e4c57c5a8f7.md |
| TLDR-8: owner's answer (STUCK-POLICY) | The owner approves adding ctrlc = "3.4" to Cargo.toml for the SIGINT handler in src/main.rs (autonomy rule 3). This approval was given before (decision 0096) and is the one the Jira checklist cites (decision 0098); the crate is available offline. On BR-14: TLDR-8 serves only the part where the detected platform is tried, then common. The --platform flag and TLDR_PLATFORM come with story TLDR-11, so cite BR-14 as partly served by this task. | docs/decisions/ae2e9363-b962-5535-a5d2-e6a04cc00c52.md |
| TLDR-9: owner's answer (STUCK-POLICY) | The openssl run was local and harmless, but the guard blocks the openssl command, so do not run it again and do not add crates. Write TLDR-9's tests without generated certificates: unit tests for how TLDR_CERT and TLDR_ALLOW_INSECURE are read and applied, a test that a missing or unreadable TLDR_CERT file fails with an error, and a test for the yellow insecure-mode warning on stderr. A real TLS handshake test is a known gap of the offline setup and is not required. | docs/decisions/c13259e1-22cf-5b19-a188-09af6c5bde8d.md |
| TLDR-9: owner's answer (STUCK-RETRY-LIMIT) | The three findings are right. Fix exactly them and change nothing else: (1) set .env("TLDR_LANGUAGE", "en") in both tests in tests/tls_insecure_cli.rs; (2) make test_ac_039__unit__allow_insecure_is_on_only_when_set_to_one also check that the value "0" leaves insecure mode off; (3) kill and wait for the spawned tldr child on every path, with a guard type whose Drop kills and reaps it. | docs/decisions/dbd27566-c689-562f-a9fb-5988d7894a1a.md |
| TLDR-18: owner's answer (STUCK-MISSING-INFO) | (a) The signature is pub fn render_page(page: &[u8], mode: DisplayMode, colors: &ColorScheme, plain: bool, out: &mut impl std::io::Write) -> std::io::Result<()>. It keeps the design's four parameters in order and adds the writer last. The unit tests pass a Vec<u8> as out and check its bytes; the CLI passes a locked stdout. | docs/decisions/42b9dd22-4d5e-4c2e-9a4e-31c310eb549d.md |
| TLDR-18: owner's answer (STUCK-RETRY-LIMIT) | The finding is right. In both test_ac_023__unit__default_styling_per_line_type (tests/render_unit.rs) and test_ac_023__default_styling_per_line_type (tests/render_cli.rs), add one assertion: on a command line with a {{parameter}} placeholder, rendered with the default colours, the placeholder's text carries no colour code (BR-20). Change nothing else. | docs/decisions/d5dce1c4-0bc4-5712-a78e-79b5084f26d6.md |
| TLDR-19: owner's answer (STUCK-MISSING-INFO) | (1) The '#', '>' and '-' markers are dropped, together with the one space that follows them; command lines lose their surrounding backticks. (2) Lines with no recognised prefix, blank lines included, are written unstyled exactly as they are. (3) Yes, the single space after a marker is removed. Each input line ends with its own newline in the output. | docs/decisions/faadc2d4-aae2-44f0-9e65-4d722270ae4d.md |
| TLDR-20: owner's answer (STUCK-CONFLICT) | plain=true stays the --markdown path only: raw page bytes, as the locked AC-016 unit test requires (BR-13; -m wins over -c). Otherwise the output is styled only when -c is given or stdout is a terminal. When it is not styled, src/cli.rs calls render_page with plain=false, so CRs are stripped and the line prefixes handled (BR-33), and removes the ANSI escape sequences from the rendered bytes before writing them to stdout. src/render.rs does not change in TLDR-20. | docs/decisions/496907f3-8acf-462a-8af9-2328402c3718.md |
| TLDR-21: owner's answer (STUCK-POLICY) | The blocked command was a loop adding #![allow(non_snake_case)] to the three test files, which is harmless; it was blocked only because the guard needs literal paths. Keep round 2's committed tests as they are and send them to review. In later edits, name each file literally and do not use shell loops or variables for write targets. | docs/decisions/01918955-933e-52c9-989b-31955d9dd680.md |
| TLDR-21: owner's answer (STUCK-RETRY-LIMIT) | The finding is right. In tests/render_options_unit.rs, strip ANSI escape codes from each rendered line before comparing, as the locked render tests do, in the AC-027, AC-028 and AC-029 unit tests. Keep the same assertions and change nothing else. | docs/decisions/dfbdbe18-b996-5886-9125-dd396628838f.md |
| TLDR-22: owner's answer (STUCK-MISSING-INFO) | (1) Make no code change: the existing src/render.rs already meets TLDR-22's subtasks and the baseline passes @AC-024 and @AC-025, so the task is done as already satisfied. (2) The local Style alias and Attribute enum stand; do not change the signature to termcolor types, because locked tests use the current types. | docs/decisions/ee1f998e-7ae8-4b3a-82bf-45e77ca1f06d.md |
| TLDR-23: owner's answer (STUCK-MISSING-INFO) | Make no code change: the existing src/cli.rs and src/render.rs already meet BR-23 and TLDR-23's subtasks, and the baseline passes @AC-027 to @AC-030, so the task is done as already satisfied. | docs/decisions/2e22484e-7bb1-41b6-9cf0-1123a31d3ce4.md |
| TLDR-13: owner's answer (STUCK-MISSING-INFO) | (1b) Compare against the resolved primary platform, the first entry of platform_list (a valid TLDR_PLATFORM, else the detected platform). Print the BR-15 warning on stderr only when the page came from another platform that is not common, and never when --platform was given. (2a) common counts: every other platform that has the page, common included, is counted and named in the BR-17 note on stderr. | docs/decisions/812cf3d3-0b0e-4b43-9994-dbefa0a00e4e.md |
| TLDR-11: owner's answer (STUCK-RETRY-LIMIT) | dismiss: R1-F1 - the finding is wrong. --platform is already restricted to VALID_PLATFORMS by clap's PossibleValuesParser in src/cli.rs (an invalid value exits 2 before any lookup), and TLDR_PLATFORM is checked against VALID_PLATFORMS in resolve_primary. No change is needed. | docs/decisions/52ce29b1-c716-539b-bddf-52b57d516f66.md |
| TLDR-11: owner's answer (STUCK-POLICY) | The failing tests were TLDR-6's, not TLDR-11's: tests/lookup_pages.rs asserted exactly one request, but the multi-platform lookup (TLDR-13, BR-17) asks every platform for the page. The owner approved a repair on TLDR-11's branch: the five mocks now expect at least one request. Re-review and re-run the merge gate; no other change. | docs/decisions/f8b24697-fdab-56c7-a2ec-d851ee601bb5.md |
| TLDR-11: owner's answer (STUCK-CONFLICT) | Already settled by escalation #81: R1-F1 was dismissed, because --platform is already restricted to VALID_PLATFORMS by clap and TLDR_PLATFORM is checked in resolve_primary. No change to platform_list or the CLI. | docs/decisions/597ed6a7-a3fd-4afa-a8ec-b571019a476c.md |
| TLDR-11: owner's answer (STUCK-POLICY) | Same cause as #83: other stories' locked CLI tests (render_cli.rs, render_options_cli.rs, tls_insecure_cli.rs) asserted exactly one page request, but the BR-17 lookup asks every platform. The owner approved the same repair on TLDR-11's branch: those mocks now expect at least one request. The whole suite passes with --no-fail-fast. Re-review and re-run the merge gate; no other change. | docs/decisions/4361cac3-ea17-5d8f-833c-d76425d857ea.md |
| TLDR-11: owner's answer (STUCK-CONFLICT) | The refusal was transient: PR #82 is mergeable with no conflict (GitHub was still computing mergeability right after the push). Re-run the merge with no change. | docs/decisions/0ab824f1-5d52-55bc-b1ac-76e231fe5a65.md |
| TLDR-11: owner's answer (STUCK-POLICY) | Review finding R6-F1 was wrong. A network error or timeout on any platform must end the lookup at once with exit 1 and the fetch-error message (AC-038, BR-25), as the locked test tests/lookup_network.rs requires: only an HTTP 404 (no page) moves on to the next platform. Fix round 2 made the lookup keep going after an error, so a stalled server now takes about 90 s and AC-038 fails. Restore the immediate return on a fetch error in src/cli.rs lookup(). Keep the R6-F2 change: every platform in platform_list is searched and counted, common included. | docs/decisions/c5ffde27-6459-5c30-85aa-6ae869a12c36.md |
| TLDR-25: owner's answer (STUCK-CONFLICT) | Output is coloured only with -c or when stdout is a terminal (escalation #73). A test has no terminal, so the AC-001 test passes -c to stand in for one and asserts the page text, ANSI colour codes in stdout, and exit 0. That checks the coloured part of AC-001. | docs/decisions/2adaf316-a00e-4a9e-87c4-b6ae0474ce5e.md |
| TLDR-26: owner's answer (STUCK-CONFLICT) | (b) Keep the design's system_cache() with no argument; the locked unit tests call it that way. The caller honours TLDR_CACHE_ENABLED=0 by skipping every cache read and write, the system cache included: that is TLDR-27's job in src/cli.rs, as its checklist says. In TLDR-26, store_page must never write into a system-cache entry (BR-05: fetched pages are stored in the user cache only). | docs/decisions/4254b5fb-f293-5ec7-8270-f22eb15c33ef.md |
| TLDR-26: owner's answer (STUCK-MISSING-INFO) | English uses the bare pages/ directory; only other languages get pages.<lang>/ (for example pages.de/ or pages.pt_BR/). It is the same rule as the page URL in BR-26 (no suffix for en) and the tldr-pages archive layout the Python client shares. | docs/decisions/108f8f01-cbff-4dbe-889d-a130b246cdbf.md |
| TLDR-27: owner's answer (STUCK-CONFLICT) | reopen-tests: In TLDR-25's test files (tests/cache_cli.rs and any other test file of this story), every page mock that can match any platform must use .expect_at_least(1) instead of .expect(1), because the lookup asks every platform for the page (BR-17, AC-046; owner answers #80, #83, #85). Change nothing else. | docs/decisions/b2fef6a4-6077-4e6f-bf69-de76b1d808f9.md |
| TLDR-27: owner's answer (STUCK-CONFLICT) | reopen-tests: In the AC-048 and AC-056 tests in tests/cache_cli.rs, the page must come from the system cache and must not be fetched for the platform it was found on: the expect(0) mock matches only that platform's page URL. Requests for the other platforms (made to count them for the BR-17 note) are allowed and may be served 404. Keep the assertions on which page is rendered and the exit code. Change nothing else. | docs/decisions/df625683-977f-496f-8054-b907de5fed88.md |
| TLDR-25: owner's answer (STUCK-MISSING-INFO) | LocalCache honours use_cache itself: LocalCache::new(config) with use_cache=false makes load_page return None and store_page write nothing, as TLDR-26's code already does. The @AC-034:unit test stands as written. The caller also skips the cache when it is off (escalation #90); both hold. | docs/decisions/5c2e939f-49e9-4dcc-90bf-7be4db862b04.md |
| TLDR-25: owner's answer (STUCK-RETRY-LIMIT) | Re-run the review with no change; the reviewer sessions ran out of context room, and the tests themselves were not rejected. | docs/decisions/76bd360c-1a1a-5f15-b871-a4aeb99e060f.md |
| TLDR-27: owner's answer (STUCK-RETRY-LIMIT) | The exact lookup rule for the plan: 1. For each platform in platform_list order, try the resolved languages in order and stop at that platform's first successful page; then go on to the next platform. There is no stop across platforms (BR-17, owner answer #80). 2. The rendered page is the first successful (platform, language) result in that order (BR-19). Later hits are only counted and named in the BR-17 note. 3. An HTTP 404 moves on to the next language or platform. A network error or timeout ends the lookup at once with exit 1 and the fetch-error message (AC-038, BR-25, owner answer #87). 4. Colour: output is styled with -c or when stdout is a terminal, otherwise the ANSI codes are stripped (owner answer #73). Cite AC-047 and BR-20 for this. | docs/decisions/5688ff3a-6c77-5c88-8f14-ff45ace987f5.md |
| TLDR-27: owner's answer (STUCK-CONFLICT) | reopen-tests: In the AC-048 and AC-056 tests in tests/cache_cli.rs, keep the expect(0) mock on the system-cache platform's page URL, and add a mock that answers HTTP 404 to every other page request (the other platforms' ls.md), so those requests are misses and the lookup succeeds from the system cache. Change nothing else. | docs/decisions/4de0bb9c-0f8e-47f6-bc07-f68e778acb7a.md |
| TLDR-28: owner's answer (STUCK-MISSING-INFO) | download_bundle returns anyhow::Result<Option<Vec<u8>>>: HTTP 404 = Ok(None), a missing bundle as its own outcome (BR-34); a network error or timeout = Err. It is the same shape as fetch_page (escalation #61), and the design's Result<Vec<u8>> is the same typo. The AC-053 unit test asserts Ok(None) on a 404. | docs/decisions/f4a7bc23-73fb-4f1f-9651-ea71da32a586.md |
| TLDR-29: owner's answer (STUCK-MISSING-INFO) | If TLDR_DOWNLOAD_CACHE_LOCATION ends in .zip, replace that .zip with -pages.<lang>.zip. Otherwise, remove any trailing slash and append -pages.<lang>.zip to the whole value. Never an error. | docs/decisions/cd109a42-54c5-4723-a285-d456d7472753.md |
| TLDR-29: owner's answer (STUCK-CONFLICT) | reopen-tests: tests/update_cli.rs does not compile: offline_server() is declared to return mockito::Server but returns the mockito::ServerGuard that Server::new() gives. Change its return type, and any caller type annotations, to mockito::ServerGuard. Make sure every test file of the story compiles. Change nothing else. | docs/decisions/120ccdba-bcec-4039-b613-64fba2031a01.md |
| TLDR-28: owner's answer (STUCK-POLICY) | The blocked command was a loop adding #![allow(non_snake_case)] to the test files, which is harmless; it was blocked only because the guard needs literal paths. Keep round 6's committed tests and send them to review. In later edits, name each file literally and do not use shell loops or variables for write targets. | docs/decisions/2a337f0d-7731-5003-b0a5-48d6951699e9.md |
| TLDR-30: owner's answer (STUCK-MISSING-INFO) | reopen-tests: In every test of this story that serves a page for one platform only (the AC-009 test included), add a mock that answers HTTP 404 to every other page request, so the other platforms are misses. The lookup asks every platform for the page (BR-17), and a non-404 error ends it with exit 1 (AC-038, owner answer #87). Change nothing else. | docs/decisions/d00c4493-42a7-4649-9120-9af32ae3d49b.md |
| TLDR-28: owner's answer (STUCK-CONFLICT) | (a) A page found in the system cache, or a fresh page in the user cache, ends the lookup with no network request (AC-007, AC-049). The BR-17 note then counts only the other platforms found in the caches. Only a cache miss goes to the network, where every platform is asked (BR-17, owner answer #80). The AC-007 and AC-049 offline tests keep expect(0) as written; the lookup in src/cli.rs is changed to match by this story's tasks. | docs/decisions/36b7c0ac-1648-4afc-9966-968669bf5b51.md |
| TLDR-28: owner's answer (STUCK-RETRY-LIMIT) | Re-run the review with no change. The reviewer sessions ran out of context room; the owner raised limits.context_fraction from 0.5 to 0.7 for this run. The tests themselves were not rejected. | docs/decisions/ce9caa87-d925-500b-9612-c2c395713945.md |
| TLDR-34: owner's answer (STUCK-MISSING-INFO) | --search searches exactly the names --list would list: the same platforms, languages and caches as BR-10 and TLDR-33. The cache counts as empty when that scope has no cached names; the BR-11 prompt to run --update then shows, with exit 0. | docs/decisions/ff76bd9f-bf64-4a2a-80ad-a2303723fd1a.md |
| TLDR-32-R1: owner's answer (STUCK-POLICY) | reopen-tests: `--search` and `--list` must list cached pages from every platform in `platform_list` (the current platform, the others, and `common`), not only the current platform's folder; most tldr pages live under `common`. Add an AC-012 test (and one for `--list`, BR-10) that caches pages only under `pages/common/`, with no page for the current platform, and checks that `--search ""` and `--search <part>` print those names and exit 0. That test fails on the current code, which prints "The cache is empty". | docs/decisions/155a6a9c-3464-5f69-8d42-2dfb4f9f3869.md |
| TLDR-32: owner's answer (STUCK-CONFLICT) | (c). Without `--platform`, `--list` and `--search` cover every platform in `platform_list()`: the current platform, every other OS platform, and `common`, with names deduplicated. With `--platform X`, they cover only `X`, as upstream `get_commands(options.platform, ...)` does. So the AC-011 test stands as written. The new AC-012/BR-10 tests cache pages only under `common`, with no `--platform`, and expect those names. | docs/decisions/259f7626-8c51-4581-b7e6-ebf74d73a978.md |

## Escalations

| Stop code | Kind | Status | Story | Task | IDs | Issue |
|---|---|---|---|---|---|---|
| STUCK-POLICY | escalation | resolved | TLDR-2 | TLDR-4 | — | D:\repos\sofware factory\.factory-workspace\ft01\e8c06681-bb43-4ffa-8f7c-947cf9b32685\runs\e8c06681-bb43-4ffa-8f7c-947cf9b32685\github\issues\ca11cc6d-8c27-52d5-91eb-c0c81e3bde2a.json |
| STUCK-MISSING-INFO | escalation | resolved | TLDR-6 | TLDR-7 | BR-25, BR-26, BR-28, BR-29 | D:\repos\sofware factory\.factory-workspace\ft01\e8c06681-bb43-4ffa-8f7c-947cf9b32685\runs\e8c06681-bb43-4ffa-8f7c-947cf9b32685\github\issues\6b059c12-f443-47dc-82af-e4fc8ac769ab.json |
| STUCK-CONFLICT | escalation | resolved | TLDR-6 | TLDR-7 | BR-25, AC-037 | D:\repos\sofware factory\.factory-workspace\ft01\e8c06681-bb43-4ffa-8f7c-947cf9b32685\runs\e8c06681-bb43-4ffa-8f7c-947cf9b32685\github\issues\3e57eb7a-6ac9-4beb-8dfe-893b7b3ac0e6.json |
| STUCK-MISSING-INFO | escalation | resolved | TLDR-6 | TLDR-8 | BR-04, AC-005 | D:\repos\sofware factory\.factory-workspace\ft01\e8c06681-bb43-4ffa-8f7c-947cf9b32685\runs\e8c06681-bb43-4ffa-8f7c-947cf9b32685\github\issues\fe6e37dc-7c2d-4f5b-ae3a-3e4c57c5a8f7.json |
| STUCK-POLICY | escalation | resolved | TLDR-6 | TLDR-8 | — | D:\repos\sofware factory\.factory-workspace\ft01\e8c06681-bb43-4ffa-8f7c-947cf9b32685\runs\e8c06681-bb43-4ffa-8f7c-947cf9b32685\github\issues\ae2e9363-b962-5535-a5d2-e6a04cc00c52.json |
| STUCK-POLICY | escalation | resolved | TLDR-9 | — | — | — |
| STUCK-RETRY-LIMIT | escalation | resolved | TLDR-9 | — | — | — |
| STUCK-MISSING-INFO | escalation | resolved | TLDR-18 | — | AC-016, AC-023, AC-026, AC-031, AC-032, AC-052, BR-20, BR-33 | — |
| STUCK-RETRY-LIMIT | escalation | resolved | TLDR-18 | — | — | — |
| STUCK-MISSING-INFO | escalation | resolved | TLDR-18 | TLDR-19 | AC-023, BR-20, AC-026, BR-22 | D:\repos\sofware factory\.factory-workspace\ft01\e8c06681-bb43-4ffa-8f7c-947cf9b32685\runs\e8c06681-bb43-4ffa-8f7c-947cf9b32685\github\issues\faadc2d4-aae2-44f0-9e65-4d722270ae4d.json |
| STUCK-CONFLICT | escalation | resolved | TLDR-18 | TLDR-20 | BR-33, AC-052, BR-13, AC-047 | D:\repos\sofware factory\.factory-workspace\ft01\e8c06681-bb43-4ffa-8f7c-947cf9b32685\runs\e8c06681-bb43-4ffa-8f7c-947cf9b32685\github\issues\496907f3-8acf-462a-8af9-2328402c3718.json |
| STUCK-POLICY | escalation | resolved | TLDR-21 | — | — | — |
| STUCK-RETRY-LIMIT | escalation | resolved | TLDR-21 | — | — | — |
| STUCK-MISSING-INFO | escalation | resolved | TLDR-21 | TLDR-22 | AC-024, AC-025, BR-20, BR-21 | D:\repos\sofware factory\.factory-workspace\ft01\e8c06681-bb43-4ffa-8f7c-947cf9b32685\runs\e8c06681-bb43-4ffa-8f7c-947cf9b32685\github\issues\ee1f998e-7ae8-4b3a-82bf-45e77ca1f06d.json |
| STUCK-MISSING-INFO | escalation | resolved | TLDR-21 | TLDR-23 | AC-027, AC-028, AC-029, AC-030, BR-23 | D:\repos\sofware factory\.factory-workspace\ft01\e8c06681-bb43-4ffa-8f7c-947cf9b32685\runs\e8c06681-bb43-4ffa-8f7c-947cf9b32685\github\issues\2e22484e-7bb1-41b6-9cf0-1123a31d3ce4.json |
| STUCK-MISSING-INFO | escalation | resolved | TLDR-11 | TLDR-13 | BR-15, BR-17, AC-045, AC-046, BR-14 | D:\repos\sofware factory\.factory-workspace\ft01\e8c06681-bb43-4ffa-8f7c-947cf9b32685\runs\e8c06681-bb43-4ffa-8f7c-947cf9b32685\github\issues\812cf3d3-0b0e-4b43-9994-dbefa0a00e4e.json |
| STUCK-RETRY-LIMIT | escalation | resolved | TLDR-11 | — | — | — |
| STUCK-POLICY | escalation | resolved | TLDR-11 | — | — | — |
| STUCK-CONFLICT | escalation | resolved | TLDR-11 | — | BR-14, AC-017, AC-043 | — |
| STUCK-POLICY | escalation | resolved | TLDR-11 | — | — | — |
| STUCK-CONFLICT | escalation | resolved | TLDR-11 | — | — | — |
| STUCK-POLICY | escalation | resolved | TLDR-11 | — | — | — |
| STUCK-CONFLICT | escalation | resolved | TLDR-25 | — | AC-001, AC-047, BR-20 | — |
| STUCK-CONFLICT | escalation | resolved | TLDR-25 | TLDR-26 | — | D:\repos\sofware factory\.factory-workspace\ft01\e8c06681-bb43-4ffa-8f7c-947cf9b32685\runs\e8c06681-bb43-4ffa-8f7c-947cf9b32685\github\issues\4254b5fb-f293-5ec7-8270-f22eb15c33ef.json |
| STUCK-MISSING-INFO | escalation | resolved | TLDR-25 | TLDR-26 | BR-05, BR-08, AC-051 | D:\repos\sofware factory\.factory-workspace\ft01\e8c06681-bb43-4ffa-8f7c-947cf9b32685\runs\e8c06681-bb43-4ffa-8f7c-947cf9b32685\github\issues\108f8f01-cbff-4dbe-889d-a130b246cdbf.json |
| STUCK-CONFLICT | escalation | resolved | TLDR-25 | TLDR-27 | AC-001, AC-046, BR-17, AC-033, AC-034, AC-048, AC-051, AC-055, AC-056 | D:\repos\sofware factory\.factory-workspace\ft01\e8c06681-bb43-4ffa-8f7c-947cf9b32685\runs\e8c06681-bb43-4ffa-8f7c-947cf9b32685\github\issues\b2fef6a4-6077-4e6f-bf69-de76b1d808f9.json |
| STUCK-CONFLICT | escalation | resolved | TLDR-25 | TLDR-27 | AC-048, AC-056, BR-17, BR-07 | D:\repos\sofware factory\.factory-workspace\ft01\e8c06681-bb43-4ffa-8f7c-947cf9b32685\runs\e8c06681-bb43-4ffa-8f7c-947cf9b32685\github\issues\df625683-977f-496f-8054-b907de5fed88.json |
| STUCK-MISSING-INFO | escalation | resolved | TLDR-25 | — | AC-034, BR-06 | — |
| STUCK-RETRY-LIMIT | escalation | resolved | TLDR-25 | — | — | — |
| STUCK-RETRY-LIMIT | escalation | resolved | TLDR-25 | TLDR-27 | — | D:\repos\sofware factory\.factory-workspace\ft01\e8c06681-bb43-4ffa-8f7c-947cf9b32685\runs\e8c06681-bb43-4ffa-8f7c-947cf9b32685\github\issues\5688ff3a-6c77-5c88-8f14-ff45ace987f5.json |
| STUCK-CONFLICT | escalation | resolved | TLDR-25 | TLDR-27 | AC-048, AC-056, BR-17, AC-038, BR-07 | D:\repos\sofware factory\.factory-workspace\ft01\e8c06681-bb43-4ffa-8f7c-947cf9b32685\runs\e8c06681-bb43-4ffa-8f7c-947cf9b32685\github\issues\4de0bb9c-0f8e-47f6-bc07-f68e778acb7a.json |
| STUCK-MISSING-INFO | escalation | resolved | TLDR-28 | — | AC-053, BR-34 | — |
| STUCK-MISSING-INFO | escalation | resolved | TLDR-28 | TLDR-29 | BR-08, BR-27 | D:\repos\sofware factory\.factory-workspace\ft01\e8c06681-bb43-4ffa-8f7c-947cf9b32685\runs\e8c06681-bb43-4ffa-8f7c-947cf9b32685\github\issues\cd109a42-54c5-4723-a285-d456d7472753.json |
| STUCK-CONFLICT | escalation | resolved | TLDR-28 | TLDR-29 | AC-053, AC-054, AC-006 | D:\repos\sofware factory\.factory-workspace\ft01\e8c06681-bb43-4ffa-8f7c-947cf9b32685\runs\e8c06681-bb43-4ffa-8f7c-947cf9b32685\github\issues\120ccdba-bcec-4039-b613-64fba2031a01.json |
| STUCK-POLICY | escalation | resolved | TLDR-28 | — | — | — |
| STUCK-MISSING-INFO | escalation | resolved | TLDR-28 | TLDR-30 | AC-009, BR-09, BR-17 | D:\repos\sofware factory\.factory-workspace\ft01\e8c06681-bb43-4ffa-8f7c-947cf9b32685\runs\e8c06681-bb43-4ffa-8f7c-947cf9b32685\github\issues\d00c4493-42a7-4649-9120-9af32ae3d49b.json |
| STUCK-CONFLICT | escalation | resolved | TLDR-28 | — | AC-007, AC-049, BR-17 | — |
| STUCK-RETRY-LIMIT | escalation | resolved | TLDR-28 | — | — | — |
| STUCK-MISSING-INFO | escalation | resolved | TLDR-32 | TLDR-34 | BR-11, BR-10, AC-012, AC-013 | D:\repos\sofware factory\.factory-workspace\ft01\e8c06681-bb43-4ffa-8f7c-947cf9b32685\runs\e8c06681-bb43-4ffa-8f7c-947cf9b32685\github\issues\ff76bd9f-bf64-4a2a-80ad-a2303723fd1a.json |
| STUCK-POLICY | escalation | resolved | TLDR-32 | TLDR-32-R1 | — | D:\repos\sofware factory\.factory-workspace\ft01\e8c06681-bb43-4ffa-8f7c-947cf9b32685\runs\e8c06681-bb43-4ffa-8f7c-947cf9b32685\github\issues\155a6a9c-3464-5f69-8d42-2dfb4f9f3869.json |
| STUCK-CONFLICT | escalation | resolved | TLDR-32 | — | AC-011, BR-10, BR-14 | — |

## Files

| File | Source | SHA-256 |
|---|---|---|
| files/plan/plan.json | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/plan/plan.json | `93a4159d0420af504a193b0651e7a65b2a1c0acf7556986af62f9d72e54dea56` |
| files/staging/deploy-1.json | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/reports/staging/deploy-1.json | `a9bbae17ab1d43f6ca82f5a981351629220663b2acf4636b63389cb9688b58da` |
| files/staging/deploy-1.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/reports/staging/deploy-1.log | `b35a6c33216fd9a50862810f56911072fd8d01c66e4e13624fc2b046455463b5` |
| files/staging/deploy-2.json | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/reports/staging/deploy-2.json | `f9244fa2fee2c4e5976dea3642613e9ca2b8283fd2ab83295bc53fec1bc43391` |
| files/staging/deploy-2.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/reports/staging/deploy-2.log | `2505f325da1ee99249ccc348875ed832eeab28523a50646a94224cf7211fc9ec` |
| files/hidden-scenarios/30ebb01e97b6.json | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/reports/hidden-scenarios/30ebb01e97b6.json | `11159d687352b52ebb8766dbf2d01ca52450231dbfc1149c9a361660a98b218b` |
| files/hidden-scenarios/hs_to_ac_map.json | verifier/e8c06681-bb43-4ffa-8f7c-947cf9b32685/hs_to_ac_map.json | `f5550fd6c4c503988fe401aa3f015a71f82c10ce12230a3940f4b07cf13842c7` |
| files/prs/TLDR-2.json | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/github/prs/TLDR-2.json | `861e7cd96b25f9a0c2b6eb5a171351b34dba51cac4f3992d8a149c491d2d81d5` |
| files/tests/TLDR-2/TLDR-3.merge-b405a439a41c.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/logs/TLDR-2/TLDR-3.merge-b405a439a41c.log | `45e3502f6826cb2d5d225f9dee13511d46e9ad151fab09223fc8fcc52711f0cb` |
| files/tests/TLDR-2/TLDR-4.merge-b405a439a41c.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/logs/TLDR-2/TLDR-4.merge-b405a439a41c.log | `f4f0f8ba5d7dda35b0a73d6c35b0e64c50ac1e3680b651d75f2113eff1032cb7` |
| files/prs/TLDR-6.json | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/github/prs/TLDR-6.json | `0495e8a8cd160825b5571159961da3bdaf7be27be3ef9a2604259b58fd1efa0e` |
| files/tests/TLDR-6/TLDR-7.merge-36470a60a202.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/logs/TLDR-6/TLDR-7.merge-36470a60a202.log | `486aadea5f45442a6d1f9122f79043cfcea1245d95df4c4848cc93b268184bbd` |
| files/tests/TLDR-6/TLDR-8.merge-36470a60a202.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/logs/TLDR-6/TLDR-8.merge-36470a60a202.log | `59cad76e37e212bad26a332ca9c475b87ec43101409d2701eb2c01be218c9271` |
| files/prs/TLDR-9.json | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/github/prs/TLDR-9.json | `52a6c8c5ce7deb62ff290b9517e5a3f8242e980416a9e1660064919658ab84c8` |
| files/tests/TLDR-9/TLDR-10.merge-c38b63c04392.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/logs/TLDR-9/TLDR-10.merge-c38b63c04392.log | `2a476cc368465b0fbed9c464256da4aa98bd4bfa5a439f333e09750e3289d691` |
| files/prs/TLDR-11.json | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/github/prs/TLDR-11.json | `1ad7ca083243cb1866c49e4d4ef83168509a444618bfbe48816c7db21c8244c5` |
| files/tests/TLDR-11/TLDR-12.merge-cf0989a303f0.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/logs/TLDR-11/TLDR-12.merge-cf0989a303f0.log | `f9c7b4b588282a60b9e6f7978a568312511bef713ce15e06f9e0721a29bdcd9c` |
| files/tests/TLDR-11/TLDR-13.merge-cf0989a303f0.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/logs/TLDR-11/TLDR-13.merge-cf0989a303f0.log | `f5cb50ce9b94c15d84c561ab37a18e7d33a1780d9d3b279edaa09d9d9c063cc6` |
| files/prs/TLDR-14.json | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/github/prs/TLDR-14.json | `74f5605b74850ddbf4029a73679c360f74e9c74b0923a832fd6f3ed5ea1abad4` |
| files/tests/TLDR-14/TLDR-15.merge-c703b508257c.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/logs/TLDR-14/TLDR-15.merge-c703b508257c.log | `a6dab953ebd9e67e9c7d054a5d0b7a493e8bbc41d612e38c2574611ab844346d` |
| files/tests/TLDR-14/TLDR-16.merge-c703b508257c.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/logs/TLDR-14/TLDR-16.merge-c703b508257c.log | `ceb24851d85465ee314e45712ea9787839f05e5cd5272bf4a43bb2fd4f20bb7e` |
| files/prs/TLDR-18.json | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/github/prs/TLDR-18.json | `94358b90e22eb9d68e8452826af0caff0731f2c68c660518e16583c857d5629e` |
| files/tests/TLDR-18/TLDR-19.merge-c0a4e352066a.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/logs/TLDR-18/TLDR-19.merge-c0a4e352066a.log | `0c09d9e90e238753ae50ca381c86b0ab709e753baa61a9db6d1a402f51ac517b` |
| files/tests/TLDR-18/TLDR-20.merge-c0a4e352066a.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/logs/TLDR-18/TLDR-20.merge-c0a4e352066a.log | `de4ba57dcf351c03a41d2fdc199be49469542ca2c172ec19a9110dcdf77d94b0` |
| files/prs/TLDR-21.json | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/github/prs/TLDR-21.json | `5d6e57c183f5286a7396d2df868f5b63c8e21f0d62470f0dae6b4d8adc4bc301` |
| files/tests/TLDR-21/TLDR-22.merge-0160641de633.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/logs/TLDR-21/TLDR-22.merge-0160641de633.log | `7ef4717607555ebaa35a81b1586592c0a1b0e09f7e3449d4868f018bbe104eeb` |
| files/tests/TLDR-21/TLDR-23.merge-0160641de633.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/logs/TLDR-21/TLDR-23.merge-0160641de633.log | `509f40816e43c7fc2ab5a9ae904686c771927203afe44f2eddb49a9f2990388b` |
| files/prs/TLDR-25.json | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/github/prs/TLDR-25.json | `868fb4e17cae6f089800c0b5832bb9953fea30d10dcd2177244f0260231082e7` |
| files/tests/TLDR-25/TLDR-26.merge-0be1b78110ab.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/logs/TLDR-25/TLDR-26.merge-0be1b78110ab.log | `3baf029a3bd774f326f29e30827f11aa0c0dbac0ac5e8d4cf7a3b2b303ddfdd7` |
| files/tests/TLDR-25/TLDR-27.merge-0be1b78110ab.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/logs/TLDR-25/TLDR-27.merge-0be1b78110ab.log | `5aadacad3384965dac1026f5624ce31a9e1353191e7774b81a9000234028e87c` |
| files/prs/TLDR-28.json | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/github/prs/TLDR-28.json | `9c37097c9f17e09ecdb0d2d6e38e6dca252e7dda9d8d6c37f82346c42e8d8143` |
| files/tests/TLDR-28/TLDR-29.merge-5e45f880ea80.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/logs/TLDR-28/TLDR-29.merge-5e45f880ea80.log | `8ae49c7c561205ff8a2ff2c9e7751bb3025dc76c75605a5eaac30f8792638d9f` |
| files/tests/TLDR-28/TLDR-30.merge-5e45f880ea80.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/logs/TLDR-28/TLDR-30.merge-5e45f880ea80.log | `761ffb3500a3b3d1eb289373acf0314fc9bd9bb755970a7857a6f0666375743b` |
| files/tests/TLDR-28/TLDR-31.merge-5e45f880ea80.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/logs/TLDR-28/TLDR-31.merge-5e45f880ea80.log | `9aeabe8804e5e3308db87a94374de32201aeb480b645fb0071cc82e4147e22d5` |
| files/prs/TLDR-32-r1.json | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/github/prs/TLDR-32-r1.json | `448ff913ddb4be136e5c6f10bc87ab715de68054a963ae851134b38d974813d4` |
| files/tests/TLDR-32/TLDR-33.merge-e10066aa7d22.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/logs/TLDR-32/TLDR-33.merge-e10066aa7d22.log | `313f86f7b4c1bb9f0e73cb3c0f60fae6ee363279e1479cbc13f184c7addee640` |
| files/tests/TLDR-32/TLDR-34.merge-e10066aa7d22.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/logs/TLDR-32/TLDR-34.merge-e10066aa7d22.log | `2012e1c077b7be634a6da8e52382d8e753c96aa0793df4448fe466d760ca27fe` |
| files/tests/TLDR-32/TLDR-32-R1.merge-e10066aa7d22.log | runs/e8c06681-bb43-4ffa-8f7c-947cf9b32685/logs/TLDR-32/TLDR-32-R1.merge-e10066aa7d22.log | `b7c4812e477473e096994281e7a8ecc6c5062f14ed72249381302220ab54c3a8` |
