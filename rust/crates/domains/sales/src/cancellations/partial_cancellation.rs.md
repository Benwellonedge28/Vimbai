<!-- Partial cancellation preserves accepted quantities; planned design only, no implementation claimed. -->

# Ownership

This file owns guarded cancellation of eligible commercial remainder.

# Does not own

This file does not own stock release, credits, payment or posting.

# Invariants

Derive cancellable quantity from pinned original line and accepted/fulfilled/cancelled quantities. Do not undo accepted units in this path; cancellation reserves exact remaining capacity once. Release and correction require independent evidence.

# Integration

~~~text
Exact qualified order-line remainder
   ↓
Partial cancellation preserves accepted quantities
   ↓
Order state and Inventory request
~~~

# Scalability

Page amendments and recheck expected line frontier.

# Determinism

Pin units, prior revision and original intent.

# Resource safety

Keep release unresolved until original cancellation decision is known.

# Errors

CancellationExceedsRemainder, StaleOrderRevision, OutcomeUnknown.

# Serialization

Line, revision, accepted/cancelled/open units and separate release state.

# Testing

**Proposed; NotRun.** Six accepted, four open, cancel three: six accepted, three cancelled, one open; no refund or restock inferred.
