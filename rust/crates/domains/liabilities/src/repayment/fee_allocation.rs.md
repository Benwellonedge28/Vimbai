<!-- Apply separately evidenced charges; planned design only, no implementation claimed. -->

# Ownership

This file owns bounded allocation against validated eligible charge components.

# Does not own

This file does not own inferring fee from residual or executing remittance.

# Invariants

Use authorized explicit charge IDs; preserve unapplied residue and no guessed fee

# Integration

~~~text
Charges and external receipt evidence
   ↓
Apply separately evidenced charges
   ↓
Liability settlement projection
~~~

# Scalability

Track exact outstanding per charge ID

# Determinism

Apply using instrument revision and prior consumed coverage

# Resource safety

Reject foreign currency or conflicting charge basis

# Errors

ChargeEvidenceMissing without effect

# Serialization

Scoped charge, allocated Money, original payment id

# Testing

**Proposed; NotRun.** USD40 applied to USD70 eligible charge leaves USD30 and never alters principal.
