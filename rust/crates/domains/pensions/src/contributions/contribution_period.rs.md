<!-- Bind contribution observation to the exact period; planned design only, no implementation claimed. -->

# Ownership

This file owns bind contribution observation to the exact period for MemberId, contribution period and fund receipt cut.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Later receipt does not rewrite original deductions

# Integration

~~~text
Scoped MemberId, contribution period and fund receipt cut
   ↓
Bind contribution observation to the exact period
   ↓
Authorized contribution period view
~~~

# Scalability

Read scoped contribution period by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding contribution period state.

# Serialization

Versioned scope, MemberId, contribution period and fund receipt cut, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** USD100 deducted remains on its original period while USD80 observed separately.
