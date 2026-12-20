<!-- Attendance proof quality gate; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify source approval on exact assignment and interval.

# Does not own

This file does not own posting or calculating pay.

# Invariants

Same total with changed A2 is mismatched evidence, not equivalent.

# Integration

~~~text
Approved attendance scope and claimed proof
   ↓
Attendance proof quality gate
   ↓
HR validation
~~~

# Scalability

Check exact scope across covered entries.

# Determinism

Pin candidate shift and qualification revision.

# Resource safety

Refuse before compiling handoff.

# Errors

EvidenceScopeMismatch.

# Serialization

Store owner refs and result, not cross-Book metadata.

# Testing

**Proposed; NotRun.** A1 proof presented for A2 cannot pass.
