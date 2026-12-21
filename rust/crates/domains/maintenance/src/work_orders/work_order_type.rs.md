<!-- Classify recorded work order categories only; planned design only, no implementation claimed. -->

# Ownership

This file owns Classify recorded work order categories only.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Document type cannot clear evidence requirements

# Integration

~~~text
Versioned classification and work evidence
   ↓
Classify recorded work order categories only
   ↓
Administrative status
~~~

# Scalability

Index or page scoped work order type data at pinned source cuts with bounded working memory

# Determinism

Verify editions before work order type qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading work order type metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible work order type proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit work order type evidence state

# Testing

**Proposed; NotRun.** Closure under repair type with failed inspection still blocked
