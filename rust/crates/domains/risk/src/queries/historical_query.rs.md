<!-- Compare exact evidence mappings at prior cut; planned design only, no implementation claimed. -->

# Ownership

This file owns compare exact evidence mappings at prior cut for HistoricCut, RiskId and evidence refs.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Current corrected links do not rewrite historical results

# Integration

~~~text
Scoped HistoricCut, RiskId and evidence refs
   ↓
Compare exact evidence mappings at prior cut
   ↓
Authorized historical query review
~~~

# Scalability

Index scoped historical query at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing historical query and history.

# Serialization

Versioned scope, HistoricCut, RiskId and evidence refs, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Swapped source facts fail qualification.
