<!-- Voucher cancellation; planned design only, no implementation claimed. -->

# Ownership

This file owns Voucher cancellation read model and evidence qualification only.

# Does not own

This file does not own Trade or payment execution, applications for funds, final regulatory decision, external submission, or source mutations.

# Invariants

Read the owner-recorded cancellation of an unsettled request; preserve already witnessed payment and route reversal separately if applicable.

# Integration

~~~text
Original scoped, time-stamped position/forecast evidence
   ↓
Voucher cancellation
   ↓
Authorized scoped evidence consumers, advisory planning and independent review
~~~

# Scalability

Read pinned, scoped ranges with stable ordered keys; bound resources, expose partial coverage and retain cut in continuation.

# Determinism

Identify exact original subject, owner, typed Money/units, observation role, effective and recorded cuts, and rule edition.

# Resource safety

Safe Rust only, with checked arithmetic and resource budgets; no credential handling or effects from read paths.

# Errors

ScopeMismatch, EvidenceIncomplete, UnsupportedEdition, or SourceRevisionConflict.

# Serialization

Serialize original scoped IDs, source cut and independent status roles; absence, explicit zero and unknown differ.

# Testing

**Proposed; NotRun.** USD 100 available, EUR 100 restricted and USD 50 expected remain distinct. A pooled total or an internal status marked completed cannot report funds transferred or available. Additional module case: BT77-15 (NotRun): Count USD 48 physically against an authorized petty-cash balance of USD 50 and submit a voucher. Expected: Preserve USD 2 shortage without modifying the approved journal or claiming voucher payment.
