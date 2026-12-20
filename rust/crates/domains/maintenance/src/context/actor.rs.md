<!-- Bind administrative actor reference and current proof; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind administrative actor reference and current proof.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Offline cached identity doesn't qualify an authorized decision

# Integration

~~~text
Identity and current rights evidence
   ↓
Bind administrative actor reference and current proof
   ↓
Work record admission
~~~

# Scalability

Index or page scoped actor data at pinned source cuts with bounded working memory

# Determinism

Verify editions before actor qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading actor metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible actor proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit actor evidence state

# Testing

**Proposed; NotRun.** Reconnect draft without approval retains pending
