<!-- Keep independently recognized acquisition and maintenance claims apart; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep independently recognized acquisition and maintenance claims apart.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Reported vendor invoice not purchase acceptance proof

# Integration

~~~text
Purchases refs and work claim
   ↓
Keep independently recognized acquisition and maintenance claims apart
   ↓
Maintenance purchasing view
~~~

# Scalability

Index or page scoped acquisition reference data at pinned source cuts with bounded working memory

# Determinism

Verify editions before acquisition reference qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading acquisition reference metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible acquisition reference proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit acquisition reference evidence state

# Testing

**Proposed; NotRun.** 10 claimed, 7 accepted and no independent acquisition unknown
