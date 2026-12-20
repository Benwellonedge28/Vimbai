<!-- Present exact recorded distance separately from time; planned design only, no implementation claimed. -->

# Ownership

This file owns Present exact recorded distance separately from time.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Distance cannot form hours cohort by numerical match

# Integration

~~~text
Qualified distance report and unit metadata
   ↓
Present exact recorded distance separately from time
   ↓
Reporting views
~~~

# Scalability

Index or page qualified distance by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for distance; replay itself creates no new effect

# Resource safety

Filter distance by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched distance evidence cannot substantiate a qualified result

# Serialization

Typed Book and distance identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Matching count in distance units does not add hours
