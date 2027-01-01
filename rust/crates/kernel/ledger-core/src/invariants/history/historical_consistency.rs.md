# src/invariants/history/historical_consistency.rs

## As built, 2027-01-01

What the books said as known on a day: only entries recorded by then count. A correction recorded later changes the view from its recording on, never the view as known before it.

| Rule | Where it is tested |
| --- | --- |
| A later correction does not change what was known before it | `a_later_correction_does_not_change_what_was_known_before_it` in this file |

## The design

# Ownership

This file owns the invariants / history / historical consistency financial integrity contract over supplied exact records and independently supplied immutable evidence.

Exact planned target: `rust/crates/kernel/ledger-core/src/invariants/history/historical_consistency.rs`. Exact pinned master: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:461](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L461). Necessary prerequisite for `rust/crates/kernel/ledger-core/src/invariants/mod.rs.md`; design only, no source implementation.

# Does not own

This file does not own Accounting interpretation, Common decimal arithmetic, financial authority, database commits, persistence or live external effects.

# Invariants

Same historical cut and input revision produce same result; newer corrections do not alter prior as-known view.

A declaration or successful metadata check is not evidence of authorization, approval, external effect or persisted state.

# Integration

```text
supplied scoped exact financial record and explicit evidence context
   ↓
invariants/history/historical_consistency contract
   ↓
typed financial record validation result or explicitly incomplete/conflicting evidence
```

# Scalability

No semantic limit is imposed on eligible record count, identifiers or exact values. Operational memory, CPU and input budgets are caller-configured; a truncated or canceled examination is explicitly incomplete, not a qualifying result.

# Determinism

Freeze source identity, exact scope, declared edition and supplied evidence before evaluation. Stable canonical ordering gives the same outcome for the same evidence; distinguish absent, invalid, and conflicting observations. Do not reorder historical records by display text or arrival timing.

# Resource safety

Use Safe Rust and scoped native concurrency in future implementation, bounded traversal and cooperative cancellation. Retain no raw credentials or unneeded private records; no I/O, state mutation or live authority effect is performed by this planned examination.

# Errors

Report invalid structure, conflicting identity, incomplete supplied context, unsupported contract version and exhausted caller budget as separate typed outcomes. Preserve original record identity with any diagnostic and do not replace missing evidence with successful defaults.

# Serialization

Version the read descriptor; preserve source identity, scope, input edition and supplied evidence references. Preserve absent/null/zero distinction. Exact money values, when present, use Common-defined exact denomination and decimal representation rather than floating-point coercion. Never serialize underlying protected evidence merely because a reference is present.

# Testing

**Proposed file-specific acceptance (NotRun):** Record 7 at cut1 and correction 2 at cut2 retain report cut1 7.

Use isolated synthetic records, record exact input/expected output and verify no external effect or owner-state change. No tests are claimed executed and no owner acceptance or runtime readiness is inferred.
