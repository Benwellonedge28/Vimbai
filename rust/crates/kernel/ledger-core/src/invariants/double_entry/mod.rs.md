## As built, 2027-01-01

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`check_double_entry` runs the minimum structure, the line structure and the balance, in that order, so the same entry is always refused for the same first reason.

| Rule | Where it is tested |
| --- | --- |
| An entry balances in each currency within six places or is refused | `an_entry_balances_in_each_currency_within_six_places_or_is_refused` in `src/tests.rs` |
| From outside the kernel | `an_unbalanced_entry_is_refused_and_nothing_is_written` in `rust/tests/financial-integrity/tests/posting_door.rs` |

# Ownership

This file owns the invariants / double entry / mod financial integrity contract over supplied exact records and independently supplied immutable evidence.

Exact planned target: `rust/crates/kernel/ledger-core/src/invariants/double_entry/mod.rs`. Exact pinned master: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:436](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L436). Necessary prerequisite for `rust/crates/kernel/ledger-core/src/invariants/mod.rs.md`; design only, no source implementation.

# Does not own

This file does not own Accounting interpretation, Common decimal arithmetic, financial authority, database commits, persistence or live external effects.

# Invariants

Combine ordinary journal minimum structure, exact signed side shape and exact totals, not permission.

A declaration or successful metadata check is not evidence of authorization, approval, external effect or persisted state.

Exact direct child contracts: `balance.rs.md`, `compound_entries.rs.md`, `exact_totals.rs.md`, `line_structure.rs.md`, `minimum_structure.rs.md`, `non_negative.rs.md`. These are the named module surface; partial child coverage yields incomplete qualification.

# Integration

```text
supplied scoped exact financial record and explicit evidence context
   ↓
invariants/double_entry/mod contract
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

**Proposed file-specific acceptance (NotRun):** Toy two valid opposing lines balance; single line with both sides 4 fails irrespective of arithmetic.

Use isolated synthetic records, record exact input/expected output and verify no external effect or owner-state change. No tests are claimed executed and no owner acceptance or runtime readiness is inferred.
