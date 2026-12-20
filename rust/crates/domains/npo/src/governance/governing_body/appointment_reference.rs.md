<!-- Qualify administrative appointment as scoped fact; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify administrative appointment as scoped fact for AppointmentId, effective interval and decision context.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Former appointment remains historical, no current release power

# Integration

~~~text
Scoped AppointmentId, effective interval and decision context
   ↓
Qualify administrative appointment as scoped fact
   ↓
Authorized appointment reference review
~~~

# Scalability

Page indexed scoped appointment reference records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior appointment reference unchanged.

# Serialization

Versioned scope, AppointmentId, effective interval and decision context, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Removed signatory cannot reuse appointment proof.
