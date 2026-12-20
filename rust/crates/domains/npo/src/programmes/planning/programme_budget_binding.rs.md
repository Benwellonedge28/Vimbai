<!-- Bind exact approved budget scope to matching programme only; planned design only, no implementation claimed. -->

# Ownership

This file owns bind exact approved budget scope to matching programme only for BudgetRef, ProgrammeId and eligible funding cut.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

No transfer of restrictions with same budget label

# Integration

~~~text
Scoped BudgetRef, ProgrammeId and eligible funding cut
   ↓
Bind exact approved budget scope to matching programme only
   ↓
Authorized programme budget binding review
~~~

# Scalability

Page indexed programme budget binding by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous programme budget binding and historical proof.

# Serialization

Versioned scope, BudgetRef, ProgrammeId and eligible funding cut, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Programme B cannot consume A balance30.
