<!-- Check exact effective mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns Check exact effective mapping.

# Does not own

This file does not own Physical work, actuation, owner release or Ledger effects.

# Invariants

Read permission is not write or release permission

# Integration

~~~text
Scoped Book context and profile applicability evidence
   ↓
Check exact effective mapping
   ↓
Maintenance reader
~~~

# Scalability

Index or page applicability by scoped source and named cut; never enumerate another Book

# Determinism

Pin owner proof revision and canonical equality before applying applicability decisions

# Resource safety

Use scoped budget/cancellation for applicability queries and do not log restricted source payloads

# Errors

Missing or mismatched applicability proof stays independently unresolved; do not fabricate a positive status

# Serialization

Typed scoped applicability reference, source version and observed cut with separate qualification status

# Testing

**Proposed; NotRun.** Allow record view without granting action
