# diagnostics/redaction.rs

## As built, 2027-01-01

What may leave the kernel in a report, a log or a metric: the code, the kind, the invariant and the position, never the text a caller sent or an amount. A field held back says it was withheld; it is never shown as empty.

| Rule | Where it is tested |
| --- | --- |
| A report carries the code and the place and never what was sent | `a_report_carries_the_code_and_the_place_and_never_what_was_sent` in this file |

## The design

# Ownership

This file owns the Ledger Core `diagnostics/redaction` contract for authorized operator or reviewer. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/diagnostics/redaction.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1704; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Apply safe field constraints before reporting, logging or metrics; withheld is not an empty value.

A diagnostic neither executes remediation nor qualifies a durable effect.

Reconciliation rule: A diagnostic output descriptor records evidence-grade and presence classification independently, without replacing withheld metadata by empty observed value.

# Integration

```text
structured scoped observations from predicate and owner layers
   ↓
rust/crates/kernel/ledger-core/src/diagnostics/redaction.rs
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

File-specific proposed acceptance (NotRun): Two synthetic diagnostic observations have absent field and withheld field markers; readback retains distinct markers and no original field payload.

[LC99-12 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, prove a safe typed outcome and no leakage or modification under incomplete evidence. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
