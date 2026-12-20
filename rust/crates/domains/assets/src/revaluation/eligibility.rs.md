<!-- Check same-scope basis eligibility for proposal; planned design only, no implementation claimed. -->

# Ownership

This file owns check same-scope basis eligibility for proposal for AssetClassRevision, source measure and policy.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Eligible candidate not recognized or posted

# Integration

~~~text
Scoped AssetClassRevision, source measure and policy
   ↓
Check same-scope basis eligibility for proposal
   ↓
Authorized eligibility review
~~~

# Scalability

Index scoped eligibility at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior eligibility and history.

# Serialization

Versioned scope, AssetClassRevision, source measure and policy, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Valid asset acceptance and eligible proposal do not prove Ledger effect.
