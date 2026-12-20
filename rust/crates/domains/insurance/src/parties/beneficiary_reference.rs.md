<!-- Beneficiary link preservation; planned design only, no implementation claimed. -->

# Ownership

This file owns beneficiary link preservation from BeneficiaryRef and policy revision.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Compare each scoped original beneficiary relationship during migration

# Integration

~~~text
Scoped BeneficiaryRef and policy revision
   ↓
Beneficiary link preservation
   ↓
Migration review
~~~

# Scalability

Page scoped beneficiary reference records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by migration review.

# Errors

UnqualifiedEvidence keeps the original beneficiary reference state unchanged.

# Serialization

Versioned scope, BeneficiaryRef and policy revision, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Equal counts with swapped beneficiaries block activation.
