<!-- Project named liabilities; planned design only, no implementation claimed. -->

# Ownership

This file owns typed liability snapshots and recognition status.

# Does not own

This file does not own Accounting recognition itself.

# Invariants

Different verified obligation keys remain separate even when they share a source contract

# Integration

~~~text
Obligation evidence owner
   ↓
Project named liabilities
   ↓
Register and authorized reports
~~~

# Scalability

Page stable snapshots by scoped liability ID

# Determinism

Freeze exact Money and classification version at cut

# Resource safety

Unqualified records excluded from authoritative recognized balance

# Errors

RecognitionUnconfirmed for unavailable proof

# Serialization

BookId, ObligationId, currency, amount and evidence status

# Testing

**Proposed; NotRun.** C2 produces distinct L1 USD100 and L2 USD50; replay creates no duplicate.
