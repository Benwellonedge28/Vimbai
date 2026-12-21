<!-- Custodian-aware migration comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns verify exact stable custody lineage in staged target.

# Does not own

This file does not own activating or transferring cargo.

# Invariants

Equal counts with swapped custodians block migration; preserve source.

# Integration

~~~text
Scoped source-target crosswalk and custody receipts
   ↓
Custodian-aware migration comparison
   ↓
Cutover gate
~~~

# Scalability

Stream immutable receipt tuples by partition.

# Determinism

Match exact custodian and predecessor without display fallback.

# Resource safety

No write eligibility from totals-only check.

# Errors

CustodianCrosswalkMismatch.

# Serialization

Retain old/new refs and coverage validity.

# Testing

**Proposed; NotRun.** Swap custodians while same count; support no activation.
