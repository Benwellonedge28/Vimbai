<!-- Status role separation; planned design only, no implementation claimed. -->

# Ownership

This file owns project planned/submitted/accepted activity states from owner proofs.

# Does not own

This file does not own granting closure.

# Invariants

Visible percent and acceptance readiness remain distinct.

# Integration

~~~text
Versioned activity report and scoped acceptance refs
   ↓
Status role separation
   ↓
Activity status reader
~~~

# Scalability

Read status per scope and cut.

# Determinism

Use stable monotonic accepted transitions with explicit correction.

# Resource safety

Missing checklist not normalized to accepted.

# Errors

AcceptancePending.

# Serialization

Keep original percentage label and qualified status separately.

# Testing

**Proposed; NotRun.** Report 100% alongside submitted and incomplete checks.
