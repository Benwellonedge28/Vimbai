<!-- Asset register versus ledger receipt reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns checking whether each proposed asset effect matches qualified durable ledger evidence.

# Does not own

This file does not own posting journals or creating register acceptance.

# Invariants

Physical acceptance is independent of posting; matching text does not prove a durable result.

# Integration

~~~text
Asset register record and owner ledger receipt
   ↓
Asset register versus ledger receipt reconciliation
   ↓
Authorized tie-out
~~~

# Scalability

Use scope/indexed operation lookups.

# Determinism

Pin both register edition and original operation identity.

# Resource safety

Do not expose unrelated ledger records or post during checks.

# Errors

ReceiptMissing and EffectMismatch remain unresolved.

# Serialization

Persist register ref, operation and qualified receipt if available.

# Testing

**Proposed; NotRun.** Physically accepted asset and matching journal description without receipt stays unposted in tie-out.
