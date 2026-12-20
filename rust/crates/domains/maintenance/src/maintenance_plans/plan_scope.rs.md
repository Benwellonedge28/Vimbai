<!-- Restrict planning associations to exact Book and object context; planned design only, no implementation claimed. -->

# Ownership

This file owns Restrict planning associations to exact Book and object context.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Same labels in two Books don't share plan or scope

# Integration

~~~text
Qualified Book and object refs
   ↓
Restrict planning associations to exact Book and object context
   ↓
Plan enrolment view
~~~

# Scalability

Index or page scoped plan scope data at pinned source cuts with bounded working memory

# Determinism

Verify editions before plan scope qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading plan scope metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible plan scope proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit plan scope evidence state

# Testing

**Proposed; NotRun.** Wrong Book cannot attach same-label equipment
