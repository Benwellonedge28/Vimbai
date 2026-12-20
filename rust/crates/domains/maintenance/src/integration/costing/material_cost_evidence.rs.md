<!-- Reference qualified material actual and source cost cut; planned design only, no implementation claimed. -->

# Ownership

This file owns Reference qualified material actual and source cost cut.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Material line evidence isn't aggregate refresh

# Integration

~~~text
Costing line proof and scoped item
   ↓
Reference qualified material actual and source cost cut
   ↓
Work cost review
~~~

# Scalability

Index or page scoped material cost evidence data at pinned source cuts with bounded working memory

# Determinism

Verify editions before material cost evidence qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading material cost evidence metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible material cost evidence proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit material cost evidence evidence state

# Testing

**Proposed; NotRun.** Known single line with no job total leaves aggregate uncertain
