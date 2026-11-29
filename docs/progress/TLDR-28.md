# TLDR-28: Cache update and clearing

Handoff records of the story's sessions (brief §7.8), rendered by the factory.
Lines marked (agent) are the agent's own notes; the others come from tool output.

## Story sessions

### test_writer attempt 1: stopped

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/-/test_writer/1`
- Commit: none
- Files changed: `tests/ac_006_update_downloads_bundle.rs`, `tests/ac_007_unit_is_fresh.rs`, `tests/ac_007_update_then_offline_ls.rs`, `tests/ac_008_clear_cache.rs`, `tests/ac_009_clear_cache_then_ls_fetches.rs`, `tests/ac_049_update_then_ls.rs`, `tests/common/mod.rs`

### test_writer attempt 2: done

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/-/test_writer/2`
- Commit: `3c6b467520a7c59cf20e7239e7bbc4d9c0e0d38b`
- Files changed: `tests/ac_006_update_downloads_bundle.rs`, `tests/ac_007_unit_is_fresh.rs`, `tests/ac_007_update_then_offline_ls.rs`, `tests/ac_008_clear_cache.rs`, `tests/ac_009_clear_cache_then_ls_fetches.rs`, `tests/ac_049_update_then_ls.rs`, `tests/common/mod.rs`

### test_reviewer attempt 1: done

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/-/test_reviewer/1`
- Commit: none

### code_reviewer attempt 1: done

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/-/code_reviewer/1`
- Commit: none
- Cost: 0.0075 USD
- Summary (agent): Reviewed TLDR-28 PR diff against ACs 006-009/049 and BRs 05/08/09/27; no important defects, three minor scope and style notes.

## Task TLDR-29

### researcher attempt 1: failed

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-29/researcher/1`
- Commit: none

### planner attempt 1: failed

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-29/planner/1`
- Commit: none

### critic attempt 1: stopped

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-29/critic/1`
- Commit: none

### critic attempt 2: done

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-29/critic/2`
- Commit: none

### planner attempt 2: failed

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-29/planner/2`
- Commit: none

### critic attempt 3: done

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-29/critic/3`
- Commit: none
- Follow-ups (agent):
  - Implementer: the --update entry point (exit 0 after download) is not in this task's files or subtasks, so AC-006 stays unserved here; do not reach into other files for it.
  - Implementer: store_bundle receives (platform, command, bytes) triples, but store_page takes (page, command, platform, language); map the arguments in the signature's order.

### implementer attempt 1: failed

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-29/implementer/1`
- Commit: none
- Files changed: `src/cache.rs`, `src/fetch.rs`

### diagnosis attempt 1: failed

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-29/diagnosis/1`
- Commit: none

### implementer attempt 2: failed

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-29/implementer/2`
- Commit: `8e2a0b2e30f4cc01534097707ae1c8867872f094`

## Task TLDR-30

### researcher attempt 1: failed

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-30/researcher/1`
- Commit: none

### planner attempt 1: done

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-30/planner/1`
- Commit: none
- Follow-ups (agent):
  - AC-009 can still fail after TLDR-30 is correct, because the TLDR-29 fetch returns HTTP 501 for non-linux platforms in the baseline run. This is a risk to watch, not something to fix in these files.

### critic attempt 1: done

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-30/critic/1`
- Commit: none

### planner attempt 2: done

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-30/planner/2`
- Commit: none
- Follow-ups (agent):
  - AC-009 also relies on the fetch behaviour from the dependency TLDR-29, which failed its last attempt; AC-009 may still fail after this task is built even if this plan is followed.

### critic attempt 2: done

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-30/critic/2`
- Commit: none

### implementer attempt 1: done

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-30/implementer/1`
- Commit: `7076adc8a2245d8258edfa07512a3cca33171faa`
- Files changed: `src/cache.rs`, `src/cli.rs`
- Follow-ups (agent):
  - Tests were not run in this session (runner's job). cargo check --all-targets and cargo fmt --check pass.
  - The clear path uses only the user cache root from LocalCache::new and never touches system_cache(), per the plan.
  - Not in the plan: the TLDR-28 test log showed AC-009 failing after clear because the network stub returned 501 for all platforms; that is for the locked tests to confirm after this change, not something addressed in these files.

## Task TLDR-31

### researcher attempt 1: failed

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-31/researcher/1`
- Commit: none

### planner attempt 1: failed

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-31/planner/1`
- Commit: none

### critic attempt 1: done

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-31/critic/1`
- Commit: none
- Follow-ups (agent):
  - Once step 1 is corrected, check that the update block still runs before the clear-cache branch and that --update alone reaches the Ok(()) return without falling into lookup_page.

### planner attempt 2: done

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-31/planner/2`
- Commit: none
- Follow-ups (agent):
  - AC-009 and AC-049 may still see HTTP 501 warnings from the network stub for platforms missing from the bundle; this is the dependency TLDR-29 fetch behaviour, not this task.

### critic attempt 2: done

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-31/critic/2`
- Commit: none

### planner attempt 3: done

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-31/planner/3`
- Commit: none

### critic attempt 3: done

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-31/critic/3`
- Commit: none

### implementer attempt 1: done

- Session: `698bb84e-35c9-43fb-8a87-8cb3b65711e7/TLDR-28/TLDR-31/implementer/1`
- Commit: `2908482c9ff5451699878f2b400d6806c5d1569f`
- Files changed: `src/cli.rs`
- Tests: `@AC-006` pass, `@AC-007` pass, `@AC-049` pass
- Checks: build pass, lint pass, typecheck pass
- Cost: 0.0059 USD
- Summary (agent): Added an `args.update` block in run() in src/cli.rs that downloads and stores the zip bundle for each resolved language (BR-08, AC-006, AC-007, AC-049), plus the extract_bundle import.
- Decisions (agent):
  - Network gate (BR-08 / D-04): with TLDR_NETWORK_ENABLED=0 the update block prints an error and exits 1 before building a PageFetcher, following the plan's step 2.
  - Failures from download_bundle and extract_bundle propagate via `?` (exit 1), so the update block never exits 0 on failure (BR-08).
  - Flow after the update block is unchanged, as the plan specified: --update alone returns Ok; --update with a command falls through to lookup_page (AC-049, BR-02); --update with --clear-cache runs the update and then the clear.
- Interfaces (agent):
  - run in src/cli.rs: new `args.update` block calling Config::from_env, PageFetcher::new, PageFetcher::download_bundle(language, &config.download_cache), extract_bundle, and LocalCache::store_bundle per language
  - extract_bundle imported into src/cli.rs from crate::fetch
- Follow-ups (agent):
  - The baseline test log showed AC-006 and AC-007 failing with 0 requests to /tldr-pages.en.zip, and AC-049 failing on 501 from the page fetch. These are for the locked test run to confirm after this change; I did not run tests.
  - The network stub in TLDR-28 returned HTTP 501 for page requests, so AC-049 may still fail on the page render step, which depends on TLDR-29/TLDR-30 fetch behaviour and is not in these files.
  - Only src/cli.rs was edited. No other files were touched, and no commit was made.
