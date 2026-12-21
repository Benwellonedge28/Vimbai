<!-- Qualified enrolment interval revision; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve historical enrollment editions with exact effective windows.

# Does not own

This file does not own changing insurer coverage or executing deduction.

# Invariants

January overlap is refused; a distinct later window need not overwrite the earlier record.

# Integration

~~~text
Current enrolment history and admitted successor
   ↓
Qualified enrolment interval revision
   ↓
Plan administration
~~~

# Scalability

Partition by worker and plan identity.

# Determinism

Compare half-open exact windows and edition.

# Resource safety

No inferred insurer status on amendment.

# Errors

OverlapConflict, EvidenceUnknown.

# Serialization

Keep predecessor/successor and validity ranges.

# Testing

**Proposed; NotRun.** Authorized later nonoverlapping successor preserves January history.
