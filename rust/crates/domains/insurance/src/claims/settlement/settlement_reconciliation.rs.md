<!-- Deduplicate matched receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns deduplicate matched receipt from OriginalOpId, evidence digest and ClaimCut.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Reproduce original assignment without consuming receipt twice

# Integration

~~~text
Scoped OriginalOpId, evidence digest and ClaimCut
   ↓
Deduplicate matched receipt
   ↓
Claim audit
~~~

# Scalability

Page scoped settlement reconciliation records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by claim audit.

# Errors

UnqualifiedEvidence keeps the original settlement reconciliation state unchanged.

# Serialization

Versioned scope, OriginalOpId, evidence digest and ClaimCut, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Lost reply and replay retain one matched receipt.
