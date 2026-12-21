<!-- Show submitted approved and observed amounts independently; planned design only, no implementation claimed. -->

# Ownership

This file owns show submitted approved and observed amounts independently for ClaimsCut, approved decisions and settled evidence.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

No payment inference from report generation

# Integration

~~~text
Scoped ClaimsCut, approved decisions and settled evidence
   ↓
Show submitted approved and observed amounts independently
   ↓
Authorized claims report view
~~~

# Scalability

Read scoped claims report by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding claims report state.

# Serialization

Versioned scope, ClaimsCut, approved decisions and settled evidence, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** USD100 submitted USD80 approved USD30 observed leaves USD50 unsettled.
