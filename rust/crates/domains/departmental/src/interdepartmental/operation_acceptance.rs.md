<!-- Beneficiary accepts exact covered service; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify only accepted units under proper recipient and revision.

# Does not own

This file does not own creating cash/ledger effect.

# Invariants

Q rev3 10 requested, 7 delivered, 6 accepted, 1 held; equality with wrong beneficiary doesn't qualify.

# Integration

~~~text
Qualified provider evidence and beneficiary receipt
   ↓
Beneficiary accepts exact covered service
   ↓
Internal service status
~~~

# Scalability

Page bound scope and source part IDs.

# Determinism

Pin request edition, recipient and unit.

# Resource safety

No status promotion from provider only.

# Errors

WrongBeneficiary, AcceptancePending.

# Serialization

Store accepted subset and independent remaining portions.

# Testing

**Proposed; NotRun.** Wrong beneficiary no effect; valid replay remains six.
