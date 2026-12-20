<!-- Manager term boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify current assignment rights at effect time.

# Does not own

This file does not own granting rights, staffing or payroll.

# Invariants

Appointment ends at 12:00; no valid effect at 12:01 with old approval or another Book current grant.

# Integration

~~~text
Versioned appointment and current actor scope
   ↓
Manager term boundary
   ↓
Administration gate
~~~

# Scalability

Check scoped intervals before protected read/write.

# Determinism

Use half-open effective time and owner authority.

# Resource safety

No unrelated Book info in error.

# Errors

ExpiredAssignment, WrongBook.

# Serialization

Serialize safe status and private exact proof refs.

# Testing

**Proposed; NotRun.** 12:01 request denied without metadata disclosure.
