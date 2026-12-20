<!-- Stable worker reference for downstream reads; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve minimal qualified subject and appointment refs.

# Does not own

This file does not own creating account, payline or posting.

# Invariants

Appointment alone does not establish Payroll enrollment or external effect.

# Integration

~~~text
Scoped authoritative worker record
   ↓
Stable worker reference for downstream reads
   ↓
Administrative integration
~~~

# Scalability

Lookup exact scoped ID.

# Determinism

Pin worker record version and Book.

# Resource safety

Do not repeat identity credentials or private attributes.

# Errors

SubjectUnverified.

# Serialization

Store opaque worker reference and exact edition.

# Testing

**Proposed; NotRun.** Qualified appointment but absent downstream receipt yields unknown outcome.
