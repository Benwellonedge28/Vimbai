# src/posting/verification/intent_binding.rs

## As built, 2027-01-01

A validation result belongs to one intent: the same Book, the same content and the same source edition. A result for an older edition of the source does not validate the intent as it stands.

| Rule | Where it is tested |
| --- | --- |
| A result for an older source edition does not validate | `a_result_for_an_older_source_edition_does_not_validate` in this file |

## The design

# Ownership

This file owns the posting / verification / intent binding financial integrity contract over supplied exact records and independently supplied immutable evidence.

Exact planned target: `rust/crates/kernel/ledger-core/src/posting/verification/intent_binding.rs`. Exact pinned master: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:650](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L650). Necessary prerequisite for `rust/crates/kernel/ledger-core/src/posting/mod.rs.md`; design only, no source implementation.

# Does not own

This file does not own Accounting interpretation, Common decimal arithmetic, financial authority, database commits, persistence or live external effects.

# Invariants

Validation reference must bind exact original scoped intent and source edition; stale reference incomplete.

A declaration or successful metadata check is not evidence of authorization, approval, external effect or persisted state.

# Integration

```text
supplied scoped exact financial record and explicit evidence context
   ↓
posting/verification/intent_binding contract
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

**Proposed file-specific acceptance (NotRun):** Intent I rev2 with validation for rev1 fails binding.

Use isolated synthetic records, record exact input/expected output and verify no external effect or owner-state change. No tests are claimed executed and no owner acceptance or runtime readiness is inferred.
