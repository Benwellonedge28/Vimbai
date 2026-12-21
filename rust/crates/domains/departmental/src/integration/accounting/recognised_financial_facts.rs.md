<!-- Financial attribution input evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify original recognized Money for allocation projection.

# Does not own

This file does not own creating a second journal.

# Invariants

USD100 recognized, attributed 60/40 equals original exactly; missing receipt or mixed currency invalidates qualification.

# Integration

~~~text
Accounting recognized facts and attribution approvals
   ↓
Financial attribution input evidence
   ↓
Departmental attribution
~~~

# Scalability

Partition amounts by original recognition identity.

# Determinism

Use exact Money and same cut.

# Resource safety

No new journal on reporting allocation.

# Errors

RecognitionUnverified, CurrencyMismatch.

# Serialization

Retain recognized owner proof and two attributed parts.

# Testing

**Proposed; NotRun.** Assert 60+40=100 with zero journal creation.
