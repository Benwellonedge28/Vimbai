<!-- Reconcile eligible trade costs; planned design only, no implementation claimed. -->

# Ownership

This file owns Compare Costing outcome to accepted trade inputs.

# Does not own

This file does not own Writing correcting journals or calculating costs.

# Invariants

Numerical match without same eligible identifiers does not certify

# Integration

~~~text
Trade refs and Costing receipt
   ↓
Reconcile eligible trade costs
   ↓
Review handoff
~~~

# Scalability

Stream comparison by stable component key

# Determinism

Fixed cut and units across sides

# Resource safety

No correction effect from report alone

# Errors

Wrong source or currency blocks certification

# Serialization

Source ids, owner cuts, discrepancy objects

# Testing

**Proposed; NotRun.** Equal totals with swapped source lines fail
