<!-- Reconcile issued value using original lot basis; planned design only, no implementation claimed. -->

# Ownership

This file owns reconcile issued value using original lot basis.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Never reread current unit price for original issue.

# Integration

~~~text
Qualified inventory evidence for consumed layer value
   ↓
Reconcile issued value using original lot basis
   ↓
Scoped cost layers reader
~~~

# Scalability

Read the scoped consumed layer value references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing consumed layer value and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing consumed layer value evidence.

# Errors

MissingConsumedLayerValueEvidence, ScopeMismatch.

# Serialization

Encode reconcile issued value using original lot basis with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Two original USD3 units retain USD6 after current price USD4.
