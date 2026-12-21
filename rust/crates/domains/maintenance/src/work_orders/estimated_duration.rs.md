<!-- Distinguish plan estimate and qualified elapsed-time evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Distinguish plan estimate and qualified elapsed-time evidence.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Estimate never closes restoration period

# Integration

~~~text
Estimate record and qualified event timeline
   ↓
Distinguish plan estimate and qualified elapsed-time evidence
   ↓
Work summary
~~~

# Scalability

Index or page scoped estimated duration data at pinned source cuts with bounded working memory

# Determinism

Verify editions before estimated duration qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading estimated duration metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible estimated duration proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit estimated duration evidence state

# Testing

**Proposed; NotRun.** Repairs 40 min no release keeps restoration open
