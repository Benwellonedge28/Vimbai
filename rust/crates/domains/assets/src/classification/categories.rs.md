<!-- Stable asset categories; planned design only, no implementation claimed. -->

# Ownership

This file owns versioned catalogue of asset register categories.

# Does not own

This file does not own capitalization or ownership inference.

# Invariants

A category identifier is stable across labels; historic labels remain tied to revision

# Integration

~~~text
Classification administrator
   ↓
Stable asset categories
   ↓
Register/report consumers
~~~

# Scalability

Page versioned categories, retain older revisions

# Determinism

Machine key not display text controls joins

# Resource safety

Validate labels before persisting

# Errors

CategoryUnavailable when unrecognized at cut

# Serialization

CategoryId, classification edition and locale

# Testing

**Proposed; NotRun.** A label rename changes no asset identity or ownership state.
