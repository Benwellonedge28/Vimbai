<!-- Maintain scoped grant eligibility as evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns maintain scoped grant eligibility as evidence for ConditionRef, requested programme and cut.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Do not grant access or allocate funds

# Integration

~~~text
Scoped ConditionRef, requested programme and cut
   ↓
Maintain scoped grant eligibility as evidence
   ↓
Authorized condition evidence review
~~~

# Scalability

Page indexed condition evidence by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous condition evidence and historical proof.

# Serialization

Versioned scope, ConditionRef, requested programme and cut, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** B remains ineligible when funds for A.
