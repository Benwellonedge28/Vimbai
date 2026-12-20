<!-- Closed-run correction proposal; planned design only, no implementation claimed. -->

# Ownership

This file owns create linked new revision-bound correction request.

# Does not own

This file does not own overwriting original run, payment or posting.

# Invariants

24 to 26 hours at USD10 leaves original USD240 and USD20 new gross adjustment only after qualification.

# Integration

~~~text
Original run receipt, qualified revised hours and rate
   ↓
Closed-run correction proposal
   ↓
Payroll approval pipeline
~~~

# Scalability

Partition by worker/run and original intent.

# Determinism

Pin original run edition and correction digest.

# Resource safety

Refuse duplicate adjustment and leave closed result unchanged.

# Errors

CorrectionConflict and SourceApprovalMissing.

# Serialization

Version exact gross deltas and original source IDs.

# Testing

**Proposed; NotRun.** Original USD240 unchanged, one USD20 proposal on replay.
