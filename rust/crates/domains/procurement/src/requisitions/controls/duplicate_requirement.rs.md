<!-- Detect duplicate requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns Classify exact evidence duplicate versus independently distinct demand.

# Does not own

This file does not own Requirement suppression by label or amount.

# Invariants

Equal totals with swapped supplier or changed basis are not identical

# Integration

~~~text
Canonical owner reference and operation digest
   ↓
Detect duplicate requirements
   ↓
Requisition intake
~~~

# Scalability

Index by evidence identity

# Determinism

Semantic equality includes exact identities

# Resource safety

No payload leakage on denied lookup

# Errors

Ambiguous duplicate quarantined

# Serialization

Receipt ref, source revision and intent digest

# Testing

**Proposed; NotRun.** Equal monetary total does not permit swapping suppliers
