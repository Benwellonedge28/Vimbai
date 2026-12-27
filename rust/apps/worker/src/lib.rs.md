# lib.rs design contract

## As built, 2026-12-26

This section describes the current code for the points listed. Everything below it is the earlier design and review history.

| Rule | Where it is tested |
| --- | --- |
| A daily run that found nothing to do sends no message | `rent_is_posted_every_month_before_the_month_is_closed` in `rust/apps/worker/tests/month_end.rs` |
| Rules due in one tick run earliest first; at the same instant a rule that closes a month runs last | `tests/month_end.rs`, `the_month_closes_with_its_depreciation_in_the_ledger` |
| Months missed while the worker was off are made up, oldest first, each charged and closed before the next. At most 24 for one rule in a tick; the rest follow in the next | `months_the_worker_missed_are_made_up_in_order` |
| Months a rule was switched off are not made up | `months_a_rule_was_switched_off_are_not_made_up` |
| Rules counted in seconds still skip what they missed | `a_repeating_rule_moves_its_due_instant_past_now` |

**Contract:** TRUST10-025 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/worker/src/lib.rs). Pinned source sampled (0ce8eaa8524155aef84503e240e861fd8ccb0247). Pinned opening lines sampled for path verification; no executed behavior claimed.

## Owned behavior

Expose scoped job orchestration only with explicit admission and original terminal lookup; never start a worker on import.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

WorkerOutcomeUncertain resolves original attempt. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-025-A1

Interrupt after possible owner acceptance and observe no duplicate mutation. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Fence stable scheduled occurrence across replacement

[Review scope](../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `0ce8eaa8524155aef84503e240e861fd8ccb0247`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Worker claiming plus authoritative store

**Typed input and preconditions:** Rule ID, BookScope, exact due instant, rule revision, run identity and lease generation; pinned deterministic due keys and Resumed/AlreadyDone branching..

**Required result:** Qualify one current owner generation, binding owner operation and successor schedule change. Completed occurrence stays stable.

**Failure/no-effect boundary:** A Resumed label or lease expiry does not authorize duplicate downstream effect.

**Acceptance cases (NotRun):**

- B111-19-A: Concurrent claimants yield one current generation commits.
- B111-19-B: Replacement after downstream post before finish resolves original effect and advances schedule once.


## Worker terminal follow-ups recover independently

### Ownership

This file owns worker outcome plus recoverable notification and schedule follow-ups.

### Does not own

This file does not own delivering notices, granting access or confirming domain effects independently.

### Invariants

Baseline stores terminal execution, requests inbox creation, then advances scheduling; already-completed runs return before those follow-ups. Qualified design persists follow-up outcomes separately and uses terminal occurrence identity for each. Recover pending follow-up without rerunning completed domain steps.

### Integration

~~~text
Terminal execution and current rule/recipient evidence
   ↓
Worker terminal follow-ups recover independently
   ↓
Worker reconciler and Notifications
~~~

### Scalability

Page pending follow-ups by occurrence with independent retry budgets.

### Determinism

Derive separate stable keys for run acknowledgment and schedule advancement from exact occurrence and revision.

### Resource safety

Keep notification optional per policy and revalidate recipient before handoff.

### Errors

NotificationUnresolved, AdvanceRevisionConflict, FollowUpCoverageIncomplete.

### Serialization

Occurrence and terminal effect, separate notification/schedule IDs and statuses.

### Testing

**Proposed; NotRun.** Interrupt after terminal run write. Recover one authorized inbox effect and one schedule advance without repeating the completed domain step.
