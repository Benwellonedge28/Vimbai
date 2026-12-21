<!-- Keep declared policy context as versioned administrative metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep declared policy context as versioned administrative metadata.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Jurisdiction field does not infer legal or physical authority

# Integration

~~~text
Versioned untrusted-to-qualified reference
   ↓
Keep declared policy context as versioned administrative metadata
   ↓
Policy issue viewer
~~~

# Scalability

Index or page scoped jurisdiction data at pinned source cuts with bounded working memory

# Determinism

Verify editions before jurisdiction qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading jurisdiction metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible jurisdiction proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit jurisdiction evidence state

# Testing

**Proposed; NotRun.** Historical profile resolution retains older context
