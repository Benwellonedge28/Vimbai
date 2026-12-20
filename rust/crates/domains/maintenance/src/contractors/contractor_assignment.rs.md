<!-- Record administrator contractor association and version; planned design only, no implementation claimed. -->

# Ownership

This file owns Record administrator contractor association and version.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Assignment isn't settlement or competent confirmation

# Integration

~~~text
Scope-qualified contractor and agreement refs
   ↓
Record administrator contractor association and version
   ↓
Work assignment view
~~~

# Scalability

Index or page scoped contractor assignment data at pinned source cuts with bounded working memory

# Determinism

Verify editions before contractor assignment qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading contractor assignment metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible contractor assignment proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit contractor assignment evidence state

# Testing

**Proposed; NotRun.** Vendor assignment didn't prove completion or posting
