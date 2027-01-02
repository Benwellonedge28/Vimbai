# diagnostics/remediation.rs

## As built, 2027-01-01

A plain next step for each kind of refusal. It is advice for the person; the kernel never carries it out.

| Rule | Where it is tested |
| --- | --- |
| Each kind has its own step and the two without a conclusion say so | `each_kind_has_its_own_step_and_the_two_without_a_conclusion_say_so` in this file |

## The design

<!-- Remediation owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `diagnostics/remediation` contract for authorized operator or reviewer. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/diagnostics/remediation.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit. The pinned owner design declares `src/diagnostics/remediation.rs` at line 1706.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Refer to the authorized owning workflow and do not attempt changes or claim a fix completed. A diagnostic neither executes remediation nor qualifies a durable effect.

# Integration

~~~text
structured scoped observations from predicate and owner layers
   ↓
Remediation owner evidence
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
