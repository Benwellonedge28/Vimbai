<!-- Accounting accounts account activity scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns account activity response projection and explicit completeness. The pinned owner design declares `src/endpoints/accounting/accounts/account_activity.rs` at line 1292.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Keep pending entries distinct from posted movements and pin account ID and cutoff.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Accounting accounts account activity scoped read
   ↓
API reader and proposed qualification fixture
~~~

# Scalability

Bound response work and retain a scoped continuation when applicable.

# Determinism

Freeze scope, observation cutoff and source edition for the isolated comparison.

# Resource safety

Use local synthetic records and safe Rust; route no writes or external effects.

# Errors

Distinguish unsupported, missing evidence, incomplete, and observed state.

# Serialization

Carry stable scoped references, source edition and explicit result status; preserve exact values when present.

# Testing

**Proposed; NotRun.** An unposted draft of 12 cannot change the previously observed activity balance of 80.
