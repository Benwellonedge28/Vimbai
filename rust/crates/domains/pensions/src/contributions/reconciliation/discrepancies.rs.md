<!-- Preserve exact mismatch by member; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve exact mismatch by member for ExpectedPosition, observed position and fixed cut.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Aggregate balance cannot conceal swapped members

# Integration

~~~text
Scoped ExpectedPosition, observed position and fixed cut
   ↓
Preserve exact mismatch by member
   ↓
Authorized discrepancies view
~~~

# Scalability

Read scoped discrepancies by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding discrepancies state.

# Serialization

Versioned scope, ExpectedPosition, observed position and fixed cut, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Two equal amount swaps generate explicit identity discrepancy.
