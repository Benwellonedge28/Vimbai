<!-- Reference succession documentation in candidate register; planned design only, no implementation claimed. -->

# Ownership

This file owns reference succession documentation in candidate register for SuccessionRef and HolderScope.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

A succession document cannot grant Book access or verified units

# Integration

~~~text
Scoped SuccessionRef and HolderScope
   ↓
Reference succession documentation in candidate register
   ↓
Authorized evidence binding review
~~~

# Scalability

Page indexed evidence binding by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous evidence binding and historical proof.

# Serialization

Versioned scope, SuccessionRef and HolderScope, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Draft record does not change outstanding shares.
