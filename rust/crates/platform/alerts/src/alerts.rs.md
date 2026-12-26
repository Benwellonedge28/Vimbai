# alerts.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Alert rules and alerts.

| Rule | Where it is tested |
| --- | --- |
| Every alert is counted | `every_alert_is_counted_past_the_first_thousand` |
| Every rule is checked against new data | Not tested past 1,000; it reads with the same function |
| The lists of rules and alerts answer at most 1,000 at once; a caller reaches the rest page by page | `every_row_of_a_book_bigger_than_the_cap_is_reachable`, in the API tests |

**Contract:** TRUST8-127 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/alerts/src/alerts.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Persist scoped alert identity and qualified disposition independent of remediation.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AlertDispositionScopeMismatch blocks foreign acknowledgment. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-127-A1

Replay original event then submit foreign acknowledgment; only original alert persists. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Qualified windowed aggregation

The active evaluator, its request schemas, manual trigger route and legacy velocity-window behavior remain unchanged. Do not reinterpret existing velocity rules as event-frequency rate. A proposed versioned aggregate route uses the [canonical window and snapshot rules](conditions/aggregate/aggregate_evaluation.rs.md) with distinct [count](conditions/aggregate/count_condition.rs.md), [sum](conditions/aggregate/sum_condition.rs.md), [average](conditions/aggregate/average_condition.rs.md) and [rate](conditions/aggregate/rate_condition.rs.md) semantics. A comparator verdict is not alert admission, cooldown completion or delivery. All new aggregate acceptance scenarios are NotRun.
