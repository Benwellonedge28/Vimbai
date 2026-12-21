<!-- Rebuild as-of view by exact evidence associations; planned design only, no implementation claimed. -->

# Ownership

This file owns rebuild as-of view by exact evidence associations for TargetCut and original record-edge correspondence.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Matching totals do not verify swapped evidence

# Integration

~~~text
Scoped TargetCut and original record-edge correspondence
   ↓
Rebuild as-of view by exact evidence associations
   ↓
Authorized historical reconstruction review
~~~

# Scalability

Index scoped historical reconstruction at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing historical reconstruction and history.

# Serialization

Versioned scope, TargetCut and original record-edge correspondence, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Swap in readback blocks acceptance.
