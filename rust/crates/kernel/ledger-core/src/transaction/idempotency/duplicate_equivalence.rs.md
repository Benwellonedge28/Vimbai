## As built, 2027-01-01

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

An operation is one request in one Book: `admit` looks for a repeat only among entries of the arriving entry's own Book, so the same operation id in another Book is never taken for a repeat (`the_same_operation_id_in_two_books_posts_in_each_and_neither_sees_the_other` in `tests/foundation.rs`).

`admit` and `content_digest`: an operation already posted with the same encoded content is a repeat, which writes nothing; with other content it is refused and the first stands. A new operation under an entry id already used is refused.

| Rule | Where it is tested |
| --- | --- |
| A repeated operation posts once and other content under it is refused | `a_repeated_operation_posts_once_and_other_content_under_it_is_refused` in `src/tests.rs` |
| From outside the kernel | `a_repeated_entry_is_posted_once` in `rust/tests/financial-integrity/tests/posting_door.rs` |

# Ownership

This file owns the transaction / idempotency / duplicate equivalence financial integrity contract over supplied exact records and independently supplied immutable evidence.

Exact planned target: `rust/crates/kernel/ledger-core/src/transaction/idempotency/duplicate_equivalence.rs`. Exact pinned master: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:711](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L711). Necessary prerequisite for `rust/crates/kernel/ledger-core/src/transaction/mod.rs.md`; design only, no source implementation.

# Does not own

This file does not own Accounting interpretation, Common decimal arithmetic, financial authority, database commits, persistence or live external effects.

# Invariants

Same operation ID, scope and exact payload edition qualifies equivalent record; different ID not deduplicated by amount.

A declaration or successful metadata check is not evidence of authorization, approval, external effect or persisted state.

# Integration

```text
supplied scoped exact financial record and explicit evidence context
   ↓
transaction/idempotency/duplicate_equivalence contract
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

**Proposed file-specific acceptance (NotRun):** Three synthetic operation observations use Book K and payload edition 4: two have original operation O17 and the same exact amount 0.125, while the third has original O18. Classify the second as equivalent documentary replay and the third as a distinct observation; do not create any effect or infer commitment.

Use isolated synthetic records, record exact input/expected output and verify no external effect or owner-state change. No tests are claimed executed and no owner acceptance or runtime readiness is inferred.
