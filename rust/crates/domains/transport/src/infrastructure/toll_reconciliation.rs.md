<!-- Observed toll versus settled amount; planned design only, no implementation claimed. -->

# Ownership

This file owns reconcile occurrence-scoped usage and charged amount.

# Does not own

This file does not own paying toll or posting.

# Invariants

Proved passage and USD2 toll establish usage and charge only absent settlement receipt; waiver separately scoped.

# Integration

~~~text
Observed passage and qualified charge/waiver references
   ↓
Observed toll versus settled amount
   ↓
Cost review
~~~

# Scalability

Read scoped occurrences by pinned cut.

# Determinism

Use exact native currency and occurrence IDs.

# Resource safety

No fee or payment inferred from unrelated receipt.

# Errors

SettlementUnknown and ExemptionScopeMismatch.

# Serialization

Retain charge, waiver and settlement separately.

# Testing

**Proposed; NotRun.** USD2 charge leaves payment and posting unknown.
