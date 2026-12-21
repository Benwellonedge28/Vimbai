<!-- Preserve scoped line count and separately accepted work; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserve scoped line count and separately accepted work.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Contractor claim doesn't authorize remaining count

# Integration

~~~text
Contractor claim and independent acceptance refs
   ↓
Preserve scoped line count and separately accepted work
   ↓
Work evidence reader
~~~

# Scalability

Index or page scoped work scope data at pinned source cuts with bounded working memory

# Determinism

Verify editions before work scope qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading work scope metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible work scope proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit work scope evidence state

# Testing

**Proposed; NotRun.** Claim10 and accepted7 keeps three pending
