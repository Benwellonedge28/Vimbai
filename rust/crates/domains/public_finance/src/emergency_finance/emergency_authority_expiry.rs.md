<!-- Emergency fiscal authority expiry; planned design only, no implementation claimed. -->

# Ownership

This file owns checking expiry independently of archived evidence and authorized purpose.

# Does not own

This file does not own declaring emergency or bypassing authority.

# Invariants

Expired authority cannot approve new actions. Prior qualified decisions stay historically verifiable.

# Integration

~~~text
Instrument edition, purpose and evaluation clock
   ↓
Emergency fiscal authority expiry
   ↓
Expenditure admission
~~~

# Scalability

Lookup exact scoped instruments under policy budget.

# Determinism

Pin explicit UTC validity endpoints and purpose code.

# Resource safety

Keep historical snapshots unchanged while denying new use.

# Errors

Expired, PurposeMismatch and UnknownAuthority distinct.

# Serialization

Record exact cutoff, original term and applicable purpose reference.

# Testing

**Proposed; NotRun.** Same amount under different purpose or after deadline fails; previous approved evidence retained.
