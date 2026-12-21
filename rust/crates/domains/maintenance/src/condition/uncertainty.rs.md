<!-- Distinguish uncertainty and missing data from negative finding; planned design only, no implementation claimed. -->

# Ownership

This file owns Distinguish uncertainty and missing data from negative finding.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

No case moves to fault confirmed on absent measurements

# Integration

~~~text
Qualified observation proof and asserted confidence status
   ↓
Distinguish uncertainty and missing data from negative finding
   ↓
Admin review
~~~

# Scalability

Index or page qualified uncertainty by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for uncertainty; replay itself creates no new effect

# Resource safety

Filter uncertainty by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched uncertainty evidence cannot substantiate a qualified result

# Serialization

Typed Book and uncertainty identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** No sample or wrong epoch yields unresolved no release
