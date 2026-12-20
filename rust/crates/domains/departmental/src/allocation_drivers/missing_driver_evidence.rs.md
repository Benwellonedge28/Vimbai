<!-- Missing qualified driver distinction; planned design only, no implementation claimed. -->

# Ownership

This file owns classify incomplete Costing inputs without default weights.

# Does not own

This file does not own running allocations on guessed facts.

# Invariants

A per-line result without final pool coverage or headcount proof remains incomplete.

# Integration

~~~text
Required driver declaration and optional proof refs
   ↓
Missing qualified driver distinction
   ↓
Allocation review
~~~

# Scalability

Check required set under bounded scan.

# Determinism

Bind exact pool and driver edition.

# Resource safety

Never default to equal shares.

# Errors

DriverEvidenceMissing.

# Serialization

Serialize missing slots separately from zero weight.

# Testing

**Proposed; NotRun.** Remove driver receipt and no 45/45 qualified fallback.
