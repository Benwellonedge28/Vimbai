<!-- Read original worker creation proof; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve separately owned creation after interruption.

# Does not own

This file does not own creating account, pay or journal.

# Invariants

HR appointment proof alone is not account/employment creation result or Payroll receipt.

# Integration

~~~text
Original employment-create operation and exact owner result
   ↓
Read original worker creation proof
   ↓
Create-status recovery
~~~

# Scalability

Index original scoped result and worker key.

# Determinism

Pin original intent and approved revision.

# Resource safety

No repeat creation while outcome unknown.

# Errors

CreationOutcomeUnknown.

# Serialization

Record appointment and employment/account stages independently.

# Testing

**Proposed; NotRun.** No creation receipt, appointment alone holds unqualified.
