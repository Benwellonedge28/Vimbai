<!-- Return precise equity evidence states; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped read request and cut-bound response types.

# Does not own

This file does not own posting or settlement.

# Invariants

Declare Approved, Posted and Settled as disjoint independently sourced evidence flags

# Integration

~~~text
Equity facts and owner receipts
   ↓
Return precise equity evidence states
   ↓
Reports and clients
~~~

# Scalability

Cursor paging across consistent cut

# Determinism

Same scoped query and cut preserve returned edition

# Resource safety

Projection never mutates source or refreshes cut silently

# Errors

CutUnavailable rather than empty authority

# Serialization

QueryCut, action ID, and explicit status vector

# Testing

**Proposed; NotRun.** Approved dividend with unresolved post remains Approved only.
