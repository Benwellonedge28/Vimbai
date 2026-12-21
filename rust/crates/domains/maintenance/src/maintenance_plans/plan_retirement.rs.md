<!-- Maintain ended plan records separately from active filters; planned design only, no implementation claimed. -->

# Ownership

This file owns Maintain ended plan records separately from active filters.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Retirement cannot delete approved historical work

# Integration

~~~text
Scoped retirement claim and effective date
   ↓
Maintain ended plan records separately from active filters
   ↓
History views
~~~

# Scalability

Index or page scoped plan retirement data at pinned source cuts with bounded working memory

# Determinism

Verify editions before plan retirement qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading plan retirement metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible plan retirement proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit plan retirement evidence state

# Testing

**Proposed; NotRun.** Superseded approved task still auditable after plan ends
