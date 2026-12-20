<!-- Proposed versus recognized fare amount; planned design only, no implementation claimed. -->

# Ownership

This file owns compare original fare and qualified change.

# Does not own

This file does not own collecting funds, settlement or posting.

# Invariants

Accepted USD30 remains until USD5 reduction is recognized; USD25 charge is not cash evidence.

# Integration

~~~text
Original fare, proposal and qualified adjustment receipt
   ↓
Proposed versus recognized fare amount
   ↓
Fare reconciliation
~~~

# Scalability

Page exact fare versions.

# Determinism

Pin currency, scope and eligible change revision.

# Resource safety

No zero substitute for missing collection.

# Errors

AdjustmentUnrecognized and CollectionUnknown.

# Serialization

Keep original, proposed and recognized role-specific Money.

# Testing

**Proposed; NotRun.** Assert USD30 with proposal only and USD25 after recognized reduction.
