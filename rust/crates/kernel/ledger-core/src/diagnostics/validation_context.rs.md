# diagnostics/validation_context.rs

## As built, 2027-01-01

The context a check ran in, reported beside its result: which Book, which operation, under which versions, and how much of the input it covered. A check that covered part of its input says so.

| Rule | Where it is tested |
| --- | --- |
| A check that covered part of its input is not complete | `a_check_that_covered_part_of_its_input_is_not_complete` in this file |

## The design

# Ownership

This file owns the Ledger Core `diagnostics/validation_context` contract for authorized operator or reviewer. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/diagnostics/validation_context.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1703; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Include allowed correlation and provenance without copying sensitive inputs.

A diagnostic neither executes remediation nor qualifies a durable effect.

Reconciliation rule: A diagnostic record retains observed source edition, correlation ID and actual grade without copying source payload into a result label.

# Integration

```text
structured scoped observations from predicate and owner layers
   ↓
rust/crates/kernel/ledger-core/src/diagnostics/validation_context.rs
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

Historical named case `LC99-12` (NotRun), exact verified owner master line 2515; [owner master](../../LEDGER-DESIGN.md).

File-specific proposed acceptance (NotRun): Two synthetic diagnostics share code C but differ source reference and edition; return each with exact metadata and distinct coverage status.

[LC99-12 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, prove a safe typed outcome and no leakage or modification under incomplete evidence. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
