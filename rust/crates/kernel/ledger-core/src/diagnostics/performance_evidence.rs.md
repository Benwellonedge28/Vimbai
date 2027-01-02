# diagnostics/performance_evidence.rs

## As built, 2027-01-01

How much work a check took, read from its budget before and after. Reported as evidence; it never changes a result.

| Rule | Where it is tested |
| --- | --- |
| The work a check spent is reported and its result is unchanged | `the_work_a_check_spent_is_reported_and_its_result_is_unchanged` in this file |

## The design

# Ownership

This file owns the Ledger Core `diagnostics/performance_evidence` contract for authorized operator or reviewer. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/diagnostics/performance_evidence.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1709; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Carry plan edition, workload, environment and grade with measured results; comparison requires equivalent input and correctness.

A diagnostic neither executes remediation nor qualifies a durable effect.

Reconciliation rule: Measured time and input coverage are independent comparison dimensions.

# Integration

```text
structured scoped observations from predicate and owner layers
   ↓
rust/crates/kernel/ledger-core/src/diagnostics/performance_evidence.rs
   ↓
authorized operator or reviewer
```

Logical typed contract: SafeCode, FindingRef, SourceGrade, ActualCoverage. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped diagnostics work. Limit cardinality and redact before persistence, metrics or reporting. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Limit cardinality and redact before persistence, metrics or reporting. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for Restricted, UnknownCause, NotRun. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with SafeCode, FindingRef, SourceGrade, ActualCoverage. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

## lc99-12-local-src-diagnostics-performance-evidence-rs

New local acceptance (NotRun): Two synthetic timing records each measure 10 units, but one covers only 3 of 5 expected input members; report incomparable coverage.

Historical reference LC99-12 below is unresolved in the exact pinned master; it is retained as historical context, not recovered execution or case evidence.

LC99-12 acceptance (historical unresolved reference) (NotRun). In this module, prove a safe typed outcome and no leakage or modification under incomplete evidence. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
