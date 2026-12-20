<!-- Redemption readback verification; planned design only, no implementation claimed. -->

# Ownership

This file owns reconcile provisional ticket observations against independent authoritative receipt.

# Does not own

This file does not own redeeming or collecting funds.

# Invariants

Two provisional observers do not equal two accepted uses; reconcile one qualified original winner or no approved effect.

# Integration

~~~text
Scoped claims and winning current owner receipt
   ↓
Redemption readback verification
   ↓
Ticket audit view
~~~

# Scalability

Page attempts separately from consumed balance.

# Determinism

Use exact original digest and edition.

# Resource safety

Unknown stays unresolved, no duplicate effect.

# Errors

ReceiptUnknown, ScopeMismatch.

# Serialization

Retain use count by verified receipt identity.

# Testing

**Proposed; NotRun.** Observe two drafts and one accepted reference; total consumed one.
