<!-- Qualify chosen profile for site; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify chosen profile for site for ProfileApplicabilityRef and site authority cut.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Unknown applicability is explicit; no fallback permission

# Integration

~~~text
Scoped ProfileApplicabilityRef and site authority cut
   ↓
Qualify chosen profile for site
   ↓
Authorized applicability view
~~~

# Scalability

Index by scoped applicability key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for applicability.

# Resource safety

Validate Book scope before external joins; retain only authorized administrative evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, ProfileApplicabilityRef and site authority cut, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Profile approved elsewhere cannot admit changed site.
