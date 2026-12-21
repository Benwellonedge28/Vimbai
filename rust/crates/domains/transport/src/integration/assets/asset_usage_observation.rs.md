<!-- Correlate exact measured usage with asset revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Correlate exact measured usage with asset revision.

# Does not own

This file does not own Physical operations, equipment control, legal clearance, posting or financial settlement.

# Invariants

Purchased fuel vs consumed fuel must not be conflated

# Integration

~~~text
Qualified usage evidence and asset ref
   ↓
Correlate exact measured usage with asset revision
   ↓
Reported usage metrics
~~~

# Scalability

Index scoped asset usage observation references and paginate under one verified cut and bounded working set

# Determinism

Pin owner issuance, exact edition and original operation before comparing asset usage observation evidence

# Resource safety

Validate scope and current access before exposing any asset usage observation metadata; Safe Rust only

# Errors

Missing, stale or mismatched asset usage observation proof is explicit and cannot produce a verified outcome

# Serialization

Typed Book, independent owner and scoped asset usage observation reference plus exact evidence cut

# Testing

**Proposed; NotRun.** 100 km, 8 L measured, 10 L purchased treated separately
