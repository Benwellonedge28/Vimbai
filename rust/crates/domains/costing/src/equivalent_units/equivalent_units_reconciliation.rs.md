<!-- Costing equivalent units reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns equivalent units reconciliation for costing.

# Does not own

This file does not own physical production, inventory mutation, payment execution or ledger posting; no operational execution, authorization or funds movement.

# Invariants

Reconcile physical and equivalent units as different quantities and verify per-cohort evidence.

# Integration

~~~text
authorized WIP, cost or resource evidence
   ↓
Costing equivalent units reconciliation contract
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

**Proposed; NotRun.** MC86-08 (NotRun): Process USD 60 beginning WIP plus USD 140 qualified new costs, with USD 150 transferred and USD 50 remaining. Expected: Conserve exact 200 and keep accepted output/Inventory/Accounting states separate. MC86-09 (NotRun): Ten physical WIP units report materials at 100% and conversion at 40%. Expected: Return 10 material-equivalent and 4 conversion-equivalent units with separate basis. Assert the equivalent units reconciliation evidence has the exact owner revision and cut; unrelated owner state remains unchanged.
