<!-- Report exact recorded coverage scope and edition; planned design only, no implementation claimed. -->

# Ownership

This file owns Report exact recorded coverage scope and edition.

# Does not own

This file does not own Official decisions, financial execution, legal characterization, or external actions.

# Invariants

Do not infer coverage admission from numeric equality

# Integration

~~~text
Independently qualified coverage observation
   ↓
Report exact recorded coverage scope and edition
   ↓
Trade case reader
~~~

# Scalability

Index or page qualified coverage by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for coverage; replay itself creates no new effect

# Resource safety

Filter coverage by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched coverage evidence cannot substantiate a qualified result

# Serialization

Typed Book and coverage identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Same amount outside covered date remains unmatched
