<!-- Report only qualified control evidence separately; planned design only, no implementation claimed. -->

# Ownership

This file owns report only qualified control evidence separately for ExposurePathCut and ControlDecisionRef.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Economic interest doesn't automatically establish control

# Integration

~~~text
Scoped ExposurePathCut and ControlDecisionRef
   ↓
Report only qualified control evidence separately
   ↓
Authorized control query review
~~~

# Scalability

Page indexed control query by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous control query and historical proof.

# Serialization

Versioned scope, ExposurePathCut and ControlDecisionRef, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** 1/4 economic exposure shown without control finding.
