# diagnostics/machine_readable.rs

## As built, 2027-01-01

A finding written for programs: a versioned record with its code, severity, grade and the coverage of the check that made it. Two findings with the same code keep their own coverage.

| Rule | Where it is tested |
| --- | --- |
| A whole and a partial finding with one code keep their own coverage | `a_whole_and_a_partial_finding_with_one_code_keep_their_own_coverage` in this file |

## The design

# Ownership

This file owns the Ledger Core `diagnostics/machine_readable` contract for authorized operator or reviewer. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/diagnostics/machine_readable.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1705; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Use versioned structures with stable codes, preserving unknown/partial status.

A diagnostic neither executes remediation nor qualifies a durable effect.

Reconciliation rule: Machine-readable findings identify the precise scope of a result and preserve the versioned diagnostic category.

# Integration

```text
structured scoped observations from predicate and owner layers
   ↓
rust/crates/kernel/ledger-core/src/diagnostics/machine_readable.rs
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

## lc99-12-local-src-diagnostics-machine-readable-rs

New local acceptance (NotRun): A complete observation and an incomplete observation share a finding code, but round trip retains actual coverage separately.

Historical reference LC99-12 below is unresolved in the exact pinned master; it is retained as historical context, not recovered execution or case evidence.

LC99-12 acceptance (historical unresolved reference) (NotRun). In this module, prove a safe typed outcome and no leakage or modification under incomplete evidence. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
