<!-- Append historical evidence corrections; planned design only, no implementation claimed. -->

# Ownership

This file owns append historical evidence corrections for EndorsementRef, original version and recorded cut.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Do not delete old holder identity or outcome evidence

# Integration

~~~text
Scoped EndorsementRef, original version and recorded cut
   ↓
Append historical evidence corrections
   ↓
Authorized amendment history view
~~~

# Scalability

Read scoped amendment history by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding amendment history state.

# Serialization

Versioned scope, EndorsementRef, original version and recorded cut, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Unknown acknowledgement resolves original unchanged amendment.
