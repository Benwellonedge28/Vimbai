<!-- Project observed resource availability facts without allocating; planned design only, no implementation claimed. -->

# Ownership

This file owns Project observed resource availability facts without allocating.

# Does not own

This file does not own Physical operations, equipment control, legal clearance, posting or financial settlement.

# Invariants

Provider absence or schema unsupported isn't availability denial or acceptance

# Integration

~~~text
Qualified availability owner receipt
   ↓
Project observed resource availability facts without allocating
   ↓
Service advisory layer
~~~

# Scalability

Index scoped availability fact references and paginate under one verified cut and bounded working set

# Determinism

Pin owner issuance, exact edition and original operation before comparing availability fact evidence

# Resource safety

Validate scope and current access before exposing any availability fact metadata; Safe Rust only

# Errors

Missing, stale or mismatched availability fact proof is explicit and cannot produce a verified outcome

# Serialization

Typed Book, independent owner and scoped availability fact reference plus exact evidence cut

# Testing

**Proposed; NotRun.** Lower-cost unqualified candidate remains nonactionable
