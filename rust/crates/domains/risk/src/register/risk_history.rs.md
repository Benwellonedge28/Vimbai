<!-- Retain historical source links; planned design only, no implementation claimed. -->

# Ownership

This file owns retain historical source links from RiskId, previous revision and EvidenceRef.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Reconciliation compares evidence edges across each revision

# Integration

~~~text
Scoped RiskId, previous revision and EvidenceRef
   ↓
Retain historical source links
   ↓
Migration audit
~~~

# Scalability

Page scoped risk history records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by migration audit.

# Errors

UnqualifiedEvidence keeps the original risk history state unchanged.

# Serialization

Versioned scope, RiskId, previous revision and EvidenceRef, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Swapped edges fail despite equal record totals.
