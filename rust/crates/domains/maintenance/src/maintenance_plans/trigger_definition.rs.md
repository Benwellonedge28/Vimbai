<!-- Define due candidate identity from explicit recurrence rules; planned design only, no implementation claimed. -->

# Ownership

This file owns Define due candidate identity from explicit recurrence rules.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Duplicate calendar and usage triggers don't create duplicate recap

# Integration

~~~text
Versioned recurrence identifiers and accepted service cut
   ↓
Define due candidate identity from explicit recurrence rules
   ↓
Planning inbox
~~~

# Scalability

Index or page scoped trigger definition data at pinned source cuts with bounded working memory

# Determinism

Verify editions before trigger definition qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading trigger definition metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible trigger definition proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit trigger definition evidence state

# Testing

**Proposed; NotRun.** Same task due once under both triggers
