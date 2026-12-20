<!-- Label records with versioned equipment taxonomy; planned design only, no implementation claimed. -->

# Ownership

This file owns Label records with versioned equipment taxonomy.

# Does not own

This file does not own Physical work, actuation, owner release or Ledger effects.

# Invariants

Matching display classifications never unify object ids

# Integration

~~~text
Scoped taxonomy and asset refs
   ↓
Label records with versioned equipment taxonomy
   ↓
Equipment filter
~~~

# Scalability

Index or page equipment classification by scoped source and named cut; never enumerate another Book

# Determinism

Pin owner proof revision and canonical equality before applying equipment classification decisions

# Resource safety

Use scoped budget/cancellation for equipment classification queries and do not log restricted source payloads

# Errors

Missing or mismatched equipment classification proof stays independently unresolved; do not fabricate a positive status

# Serialization

Typed scoped equipment classification reference, source version and observed cut with separate qualification status

# Testing

**Proposed; NotRun.** Same equipment label in Books A and B stays distinct
