<!-- Scope of insurance report edition; planned design only, no implementation claimed. -->

# Ownership

This file owns audience and input coverage for an assembled report edition.

# Does not own

This file does not own issuance approval, transmission or ledger receipt ownership.

# Invariants

Scope binds frozen inputs to the exact review edition; assembling totals does not approve publication.

# Integration

~~~text
Authorized report request and frozen evidence
   ↓
Scope of insurance report edition
   ↓
Approval and report readers
~~~

# Scalability

Page evidence without widening authorized scope.

# Determinism

Freeze register edition, dates and filters.

# Resource safety

Do not release content before independent authorization.

# Errors

PendingApproval differs from ChangedEdition and IncompleteEvidence.

# Serialization

Record report scope, cutoff and distinct approval reference.

# Testing

**Proposed; NotRun.** Without approval an assembled report is not published and totals do not establish posting.
