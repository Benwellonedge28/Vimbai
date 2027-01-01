# src/validation/report.rs

## As built, 2027-01-01

A validation report: the exact totals, every finding, and whether the whole entry was checked. Totals over only the lines that passed their own checks are never reported as the entry balancing.

| Rule | Where it is tested |
| --- | --- |
| Equal totals with a bad line do not balance | `equal_totals_with_a_bad_line_do_not_balance` in this file |

## The design

<!-- Report owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `validation/report` contract for qualified posting preparer. The pinned owner design declares `src/validation/report.rs` at line 513.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Retain exact totals and classified findings; partial structurally valid totals never establish whole-journal balance. Legacy float results never supply exact posting qualification.

# Integration

~~~text
complete declared journal group and applicable policy evidence
   ↓
Report owner evidence
   ↓
qualified posting preparer
~~~

# Scalability

No semantic limit is imposed on eligible scoped validation work. Use bounded deterministic validation and mark any unchecked mandatory predicate. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Use bounded deterministic validation and mark any unchecked mandatory predicate. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for InvalidLine, Unbalanced, IncompleteEvidence. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with ValidationRequest, ExactTotals, OrderedViolations, ActualCoverage. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: Debit 123456789012345678901.550001 and credit 123456789012345678901.550002 have the same rounded display. A second fixture has a line with nonzero debit and credit. Expected: Exact validation rejects the residual of 0.000001. The malformed fixture reports structure and must not certify full totals. At this module, retain separate scoped records from before and after an unavailable required observation; preserve the previously qualified value and make local coverage visibly incomplete.
