<!-- Append policy revisions with effective-cut history; planned design only, no implementation claimed. -->

# Ownership

This file owns append policy revisions with effective-cut history for AmendmentRef, original RuleSet and recorded cut.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Prior overlapping facts remain visible and unresolved

# Integration

~~~text
Scoped AmendmentRef, original RuleSet and recorded cut
   ↓
Append policy revisions with effective-cut history
   ↓
Authorized amendment review
~~~

# Scalability

Index scoped amendment at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing amendment and history.

# Serialization

Versioned scope, AmendmentRef, original RuleSet and recorded cut, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Correction never silently doubles service credited.
