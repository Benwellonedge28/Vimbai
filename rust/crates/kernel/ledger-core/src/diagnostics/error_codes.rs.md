# diagnostics/error_codes.rs

## As built, 2027-01-01

The kind of each refusal, so a caller can tell a wrong fact from a missing piece of evidence, a clash with something already held, a format it cannot read, or work that ran out. The code of each error is stable whatever its wording.

| Rule | Where it is tested |
| --- | --- |
| A wrong fact a clash missing evidence an unknown format and running out are told apart | `a_wrong_fact_a_clash_missing_evidence_an_unknown_format_and_running_out_are_told_apart` in this file |

## The design

<!-- Error Codes owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `diagnostics/error_codes` contract for authorized operator or reviewer. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/diagnostics/error_codes.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit. The pinned owner design declares `src/diagnostics/error_codes.rs` at line 1700.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Use stable codes independent of copy and separate invalid facts from missing evidence and unknown outcome. A diagnostic neither executes remediation nor qualifies a durable effect.

# Integration

~~~text
structured scoped observations from predicate and owner layers
   ↓
Error Codes owner evidence
   ↓
authorized operator or reviewer
~~~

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

**Proposed; NotRun.** Given: A reconciliation diagnostic lacks authorization to show a linked third party and no durable corrective action exists. Expected: Record safe limited reason and do not disclose the party or execute or claim a correction. At this module, retain separate scoped records from before and after an unavailable required observation; preserve the previously qualified value and make local coverage visibly incomplete.
