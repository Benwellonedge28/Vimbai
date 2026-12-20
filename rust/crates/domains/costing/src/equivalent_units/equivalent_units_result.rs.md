<!-- Costing equivalent units result contract; planned design only, no implementation claimed. -->

# Ownership

This file owns equivalent units result for costing.

# Does not own

This file does not own physical production, inventory mutation, payment execution or ledger posting; no operational execution, authorization or funds movement.

# Invariants

Return exact material and conversion quantities separately with denominator and completeness.

# Integration

~~~text
authorized WIP, cost or resource evidence
   ↓
Costing equivalent units result contract
   ↓
authorized costing, reporting or Accounting consumer
~~~

# Scalability

No semantic limit is imposed on qualified records, native amounts or revisions. Use configurable budgets and stable cursors.

# Determinism

Freeze exact party, scope, source cut, currency and revisions. Equivalent replay cannot change monetary allocation.

# Resource safety

Use Safe Rust. Bound resource use, resume verified checkpoints and release transient state on cancellation.

# Errors

Distinguish invalid, unauthorized, partial, incomplete, conflicting and unknown outcomes. Never report unverified effects.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** MC86-09 (NotRun): Ten physical WIP units report materials at 100% and conversion at 40%. Expected: Return 10 material-equivalent and 4 conversion-equivalent units with separate basis. MC86-10 (NotRun): Compare fully covered zero denominator and missing actual capacity measure. Expected: Return Undefined for verified zero denominator and Incomplete for missing coverage. Assert the equivalent units result evidence has the exact owner revision and cut; unrelated owner state remains unchanged.
