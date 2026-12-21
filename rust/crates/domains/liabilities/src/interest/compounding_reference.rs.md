<!-- Qualify explicit compounding convention revision; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify explicit compounding convention revision for TermsEdition, convention ref and exact dates.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Do not infer monthly recurrence from legacy alone

# Integration

~~~text
Scoped TermsEdition, convention ref and exact dates
   ↓
Qualify explicit compounding convention revision
   ↓
Authorized compounding reference review
~~~

# Scalability

Index scoped compounding reference at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior compounding reference and history.

# Serialization

Versioned scope, TermsEdition, convention ref and exact dates, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Irregular due dates remain precise under stated basis.
