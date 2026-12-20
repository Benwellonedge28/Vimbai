<!-- Store versioned work-type labels; planned design only, no implementation claimed. -->

# Ownership

This file owns Store versioned work-type labels.

# Does not own

This file does not own Physical work, actuation, owner release or Ledger effects.

# Invariants

Old classifications remain attached to older work

# Integration

~~~text
Published work codes
   ↓
Store versioned work-type labels
   ↓
Historical planning view
~~~

# Scalability

Index or page work classification by scoped source and named cut; never enumerate another Book

# Determinism

Pin owner proof revision and canonical equality before applying work classification decisions

# Resource safety

Use scoped budget/cancellation for work classification queries and do not log restricted source payloads

# Errors

Missing or mismatched work classification proof stays independently unresolved; do not fabricate a positive status

# Serialization

Typed scoped work classification reference, source version and observed cut with separate qualification status

# Testing

**Proposed; NotRun.** Superseded taxonomy does not rewrite previous event
