<!-- Publish structured stale and unknown outcome classifications; planned design only, no implementation claimed. -->

# Ownership

This file owns Publish structured stale and unknown outcome classifications.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Missing reply must not be reshaped as definite rejection

# Integration

~~~text
Owner operation result and scoped evidence
   ↓
Publish structured stale and unknown outcome classifications
   ↓
Operations reader
~~~

# Scalability

Index or page scoped errors data at pinned source cuts with bounded working memory

# Determinism

Verify editions before errors qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading errors metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible errors proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit errors evidence state

# Testing

**Proposed; NotRun.** Lost reply after commit remains unknown until original lookup
