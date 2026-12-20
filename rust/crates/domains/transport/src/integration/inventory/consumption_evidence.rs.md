<!-- Attach exact consumption observations with compatible units; planned design only, no implementation claimed. -->

# Ownership

This file owns Attach exact consumption observations with compatible units.

# Does not own

This file does not own Physical operations, equipment control, legal clearance, posting or financial settlement.

# Invariants

Availability and purchase quantities cannot stand in for consumption

# Integration

~~~text
Qualified measured evidence
   ↓
Attach exact consumption observations with compatible units
   ↓
Consumption projection
~~~

# Scalability

Index scoped consumption evidence references and paginate under one verified cut and bounded working set

# Determinism

Pin owner issuance, exact edition and original operation before comparing consumption evidence evidence

# Resource safety

Validate scope and current access before exposing any consumption evidence metadata; Safe Rust only

# Errors

Missing, stale or mismatched consumption evidence proof is explicit and cannot produce a verified outcome

# Serialization

Typed Book, independent owner and scoped consumption evidence reference plus exact evidence cut

# Testing

**Proposed; NotRun.** 8 L measure vs 10 L purchased distinguishes fact types
