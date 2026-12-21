<!-- Allow scoped draft operation capture offline; planned design only, no implementation claimed. -->

# Ownership

This file owns Allow scoped draft operation capture offline.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Transport or local status not authoritative posting

# Integration

~~~text
Local draft and fresh owner proof
   ↓
Allow scoped draft operation capture offline
   ↓
Sync admission
~~~

# Scalability

Use the scoped offline policy key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for offline policy and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound offline policy evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale offline policy remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct offline policy qualification tags

# Testing

**Proposed; NotRun.** Offline approval and accepted invoice still posting unknown
