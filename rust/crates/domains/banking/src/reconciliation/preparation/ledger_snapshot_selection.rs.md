<!-- Pin requested historical journal cut; planned design only, no implementation claimed. -->

# Ownership

This file owns Authorized snapshot ref.

# Does not own

This file does not own Rebuilding postings.

# Invariants

Equal totals cannot replace original account IDs or cut.

# Integration

~~~text
Ledger snapshot
   ↓
Pin requested historical journal cut
   ↓
Reconciliation
~~~

# Scalability

Page frozen journal.

# Determinism

Pin account and epoch.

# Resource safety

No latest fallback.

# Errors

SnapshotMismatch.

# Serialization

Snapshot account and cut IDs.

# Testing

**Proposed; NotRun.** Equal historical totals across accounts block swap.
