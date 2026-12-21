<!-- Recover manual timesheet decision; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve existing qualified approval receipt.

# Does not own

This file does not own approving a second operation or changing payroll.

# Invariants

Lost response doesn't mean approval absent; revoked offline authority doesn't become effective on reconnect.

# Integration

~~~text
Original timesheet approval operation and authoritative owner lookup
   ↓
Recover manual timesheet decision
   ↓
Time review resume
~~~

# Scalability

Index original scoped decisions.

# Determinism

Validate exact proposal and version.

# Resource safety

Don't certify downstream pay or ledger.

# Errors

ApprovalOutcomeUnknown.

# Serialization

Separate approved and attempted operation records.

# Testing

**Proposed; NotRun.** Simulate lost reply and assert one owner approval.
