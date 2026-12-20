<!-- Check historical approval separately from current read context; planned design only, no implementation claimed. -->

# Ownership

This file owns check historical approval separately from current read context for ApprovalEpoch and ReportedActionCut.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Policy update not posting/distribution confirmation

# Integration

~~~text
Scoped ApprovalEpoch and ReportedActionCut
   ↓
Check historical approval separately from current read context
   ↓
Authorized approval guard review
~~~

# Scalability

Page indexed approval guard by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous approval guard and historical proof.

# Serialization

Versioned scope, ApprovalEpoch and ReportedActionCut, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Dividend remains approved-only with missing Ledger.
