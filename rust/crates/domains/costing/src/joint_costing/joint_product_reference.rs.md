<!-- Costing joint product reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns joint product reference for costing.

# Does not own

This file does not own physical production, inventory mutation, payment execution or ledger posting; no operational execution, authorization or funds movement.

# Invariants

Bind exact qualified output and identity, not same sell price or reported quantity.

# Integration

~~~text
authorized WIP, cost or resource evidence
   ↓
Costing joint product reference contract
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

**Proposed; NotRun.** MC86-11 (NotRun): Allocate USD 100 joint cost under fixed 2:1 native weights and approved cent rounding. Expected: Allocate USD 66.67 and USD 33.33, exactly USD 100 with displayed residual rule. MC86-13 (NotRun): Restore matching costs but swap input lot versus finished output links. Expected: Refuse activation and preserve prior histories and staged differing relations. Assert the joint product reference evidence has the exact owner revision and cut; unrelated owner state remains unchanged.
