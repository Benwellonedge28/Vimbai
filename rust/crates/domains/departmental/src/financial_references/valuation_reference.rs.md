<!-- Evidence role for stock-derived value; planned design only, no implementation claimed. -->

# Ownership

This file owns link qualified valuation evidence separately from receipt and accounting.

# Does not own

This file does not own writing inventory or posting financial effects.

# Invariants

Approved stock request and dispatch don't establish physical acceptance, cost aggregation, or financial commitment.

# Integration

~~~text
Inventory stages and optional Costing reference
   ↓
Evidence role for stock-derived value
   ↓
Department cost evidence view
~~~

# Scalability

Read qualified scope proofs in batches.

# Determinism

Match exact quantity, owner and scope.

# Resource safety

Cross-Book equal amounts not accepted.

# Errors

ValuationUnverified, ScopeMismatch.

# Serialization

Retain per-stage references and independent value.

# Testing

**Proposed; NotRun.** USD15 candidate plus draft journal is not posted.
