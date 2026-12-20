<!-- Present qualified amount of observed partial evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Present qualified amount of observed partial evidence.

# Does not own

This file does not own Official decisions, financial execution, legal characterization, or external actions.

# Invariants

A partial proof must not settle entire original or unrelated lines

# Integration

~~~text
External observations and obligation scope
   ↓
Present qualified amount of observed partial evidence
   ↓
Settlement history
~~~

# Scalability

Index or page qualified partial settlement by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for partial settlement; replay itself creates no new effect

# Resource safety

Filter partial settlement by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched partial settlement evidence cannot substantiate a qualified result

# Serialization

Typed Book and partial settlement identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** One matched portion plus same-size unrelated receipt remains partial
