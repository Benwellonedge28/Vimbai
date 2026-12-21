<!-- Preserve frozen proposal terms; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve frozen proposal terms for ProposedVersion, QuoteRef and expiration.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Proposed terms are not bound coverage

# Integration

~~~text
Scoped ProposedVersion, QuoteRef and expiration
   ↓
Preserve frozen proposal terms
   ↓
Authorized proposal view
~~~

# Scalability

Read scoped proposal by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding proposal state.

# Serialization

Versioned scope, ProposedVersion, QuoteRef and expiration, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Repriced successor leaves USD100 proposal identical.
