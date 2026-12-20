<!-- Link qualified same-unit fuel inventory evidence reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Link qualified same-unit fuel inventory evidence reference.

# Does not own

This file does not own Physical operations, equipment control, legal clearance, posting or financial settlement.

# Invariants

Purchased amount isn't measured consumption

# Integration

~~~text
Inventory observation and typed unit
   ↓
Link qualified same-unit fuel inventory evidence reference
   ↓
Fuel evidence view
~~~

# Scalability

Index scoped fuel item reference references and paginate under one verified cut and bounded working set

# Determinism

Pin owner issuance, exact edition and original operation before comparing fuel item reference evidence

# Resource safety

Validate scope and current access before exposing any fuel item reference metadata; Safe Rust only

# Errors

Missing, stale or mismatched fuel item reference proof is explicit and cannot produce a verified outcome

# Serialization

Typed Book, independent owner and scoped fuel item reference reference plus exact evidence cut

# Testing

**Proposed; NotRun.** 10 L purchased doesn't replace8 L consumed
