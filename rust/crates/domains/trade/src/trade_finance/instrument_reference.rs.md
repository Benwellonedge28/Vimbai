<!-- Store precise external instrument pointer and issuer scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Store precise external instrument pointer and issuer scope.

# Does not own

This file does not own Official decisions, financial execution, legal characterization, or external actions.

# Invariants

Case alias cannot substitute verified issuer and instrument ids

# Integration

~~~text
Qualified issuer and source ref
   ↓
Store precise external instrument pointer and issuer scope
   ↓
Trade evidence viewer
~~~

# Scalability

Index or page qualified instrument reference by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for instrument reference; replay itself creates no new effect

# Resource safety

Filter instrument reference by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched instrument reference evidence cannot substantiate a qualified result

# Serialization

Typed Book and instrument reference identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Reused local identifier from another issuer rejected
