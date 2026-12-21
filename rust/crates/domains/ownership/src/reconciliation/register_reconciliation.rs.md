<!-- Compare exact issuer and holder register rows; planned design only, no implementation claimed. -->

# Ownership

This file owns compare exact issuer and holder register rows for SourceCut, TargetCut and scoped IDs.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Matching counts alone cannot pass

# Integration

~~~text
Scoped SourceCut, TargetCut and scoped IDs
   ↓
Compare exact issuer and holder register rows
   ↓
Authorized register reconciliation review
~~~

# Scalability

Page indexed register reconciliation by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous register reconciliation and historical proof.

# Serialization

Versioned scope, SourceCut, TargetCut and scoped IDs, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Class mapped to wrong issuer holds cutover.
