> **Do not create this Rust file.** The worked-out figures are kept on the run record by `registry.rs`. Reason and full list: [the folder page](mod.rs.md). The rest of this page is kept as
> design history.

<!-- Immutable calculation result basis; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze governed input and exact gross result for approved run.

# Does not own

This file does not own approving adjustment or paying worker.

# Invariants

Original 24 hours × USD10 produces USD240 only; separately admitted +2 remains different result.

# Integration

~~~text
Qualified time and exact terms at frozen run cut
   ↓
Immutable calculation result basis
   ↓
Run history
~~~

# Scalability

Page worker results under immutable edition.

# Determinism

Use exact Money and original source identities.

# Resource safety

Never recalculate closed result due to late input.

# Errors

SnapshotMismatch.

# Serialization

Store original calculation basis and year/period fields.

# Testing

**Proposed; NotRun.** Late +2 hr retains closed 240; no posting proof.
