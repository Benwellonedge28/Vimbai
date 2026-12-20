<!-- Check evidence-policy configuration; planned design only, no implementation claimed. -->

# Ownership

This file owns Check evidence-policy configuration.

# Does not own

This file does not own Physical work, actuation, owner release or Ledger effects.

# Invariants

Unknown proof type cannot silently fall back

# Integration

~~~text
Draft policy revision
   ↓
Check evidence-policy configuration
   ↓
Administrative configuration
~~~

# Scalability

Index or page validation by scoped source and named cut; never enumerate another Book

# Determinism

Pin owner proof revision and canonical equality before applying validation decisions

# Resource safety

Use scoped budget/cancellation for validation queries and do not log restricted source payloads

# Errors

Missing or mismatched validation proof stays independently unresolved; do not fabricate a positive status

# Serialization

Typed scoped validation reference, source version and observed cut with separate qualification status

# Testing

**Proposed; NotRun.** Unsupported proof prevents positive qualification
