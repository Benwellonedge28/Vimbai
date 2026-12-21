<!-- Preserve prior service credit facts across amendment; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve prior service credit facts across amendment for RuleAmendment, Predecessor and recorded cut.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Historical service never disappears when overlap found

# Integration

~~~text
Scoped RuleAmendment, Predecessor and recorded cut
   ↓
Preserve prior service credit facts across amendment
   ↓
Authorized amendments review
~~~

# Scalability

Index scoped amendments at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing amendments and history.

# Serialization

Versioned scope, RuleAmendment, Predecessor and recorded cut, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Original and corrected periods remain accessible.
