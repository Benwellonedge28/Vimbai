<!-- Present stated consequence categories without automated action; planned design only, no implementation claimed. -->

# Ownership

This file owns Present stated consequence categories without automated action.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Unknown and observed consequences stay separate

# Integration

~~~text
Approved consequence profile and source revisions
   ↓
Present stated consequence categories without automated action
   ↓
Record review
~~~

# Scalability

Index or page qualified consequence profile by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for consequence profile; replay itself creates no new effect

# Resource safety

Filter consequence profile by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched consequence profile evidence cannot substantiate a qualified result

# Serialization

Typed Book and consequence profile identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Scenario forecast not displayed as confirmed occurrence
