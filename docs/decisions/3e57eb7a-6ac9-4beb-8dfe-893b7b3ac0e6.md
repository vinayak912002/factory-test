# Owner's answer to escalation 3e57eb7a-6ac9-4beb-8dfe-893b7b3ac0e6

- Stop code: STUCK-CONFLICT
- Run: e8c06681-bb43-4ffa-8f7c-947cf9b32685
- Story: TLDR-6
- Task: TLDR-7
- Answered: 2026-11-30T13:50:45.007953+00:00
- Answered by: vinayak912002
- Issue: https://github.com/vinayak912002/factory-test/issues/62
- Cited IDs: BR-25, AC-037

## Question

Step 4 of the approved plan says to build the blocking client with `.read_timeout(10s)` plus `.connect_timeout(10s)`, and to set no whole-request `timeout`. The locked reqwest version (0.12.28, Cargo.lock) has no `read_timeout` method on `reqwest::blocking::ClientBuilder`; `cargo check` fails with E0599 at src/fetch.rs:28. BR-25 requires a 10-second connection and read timeout. How should PageFetcher::new meet the read timeout without the plan's forbidden whole-request timeout? Note that the plan also forbids adding dependencies (no Cargo.toml edit is in the plan's files), so upgrading reqwest is not an option I can take on my own.

## Options

- Use .timeout(10s) on the blocking client (a whole-request timeout; this changes the plan's no-whole-request-timeout rule and also caps the later zip download at 10s)
- Use only .connect_timeout(10s) and drop the read timeout (BR-25's read timeout is then not met)
- Add the read timeout through a different mechanism that the plan permits (e.g. a timeout on the response body reads), named in a revised step
- Allow a Cargo.toml / reqwest version change to a version whose blocking builder has read_timeout, and add Cargo.toml to the plan's files

## Answer

The blocking ClientBuilder in the locked reqwest 0.12.28 has no read_timeout; do not change Cargo.toml. Build the client with .connect_timeout(Duration::from_secs(10)) and .timeout(None) (no client-wide limit), and give each page request in fetch_page its own .timeout(Duration::from_secs(10)) on the blocking RequestBuilder. That meets BR-25 for page fetches and leaves the later zip download free to set its own limit.
