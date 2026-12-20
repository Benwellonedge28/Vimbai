<!-- Commencement independently qualified; planned design only, no implementation claimed. -->

# Ownership

This file owns verify operative commencement for approved appointment.

# Does not own

This file does not own creating active access or driving payroll.

# Invariants

Before start, offer acceptance alone is not actual commencement.

# Integration

~~~text
Accepted offer and operative start witness
   ↓
Commencement independently qualified
   ↓
Employment lifecycle read
~~~

# Scalability

Read scoped commencement histories.

# Determinism

Pin approved start and actual event distinct with exact revision.

# Resource safety

Private metadata reference withheld unless authorized.

# Errors

CommencementUnverified.

# Serialization

Keep offer acceptance, proposed start and actual confirmation separate.

# Testing

**Proposed; NotRun.** Accept pre-start and ensure no active worker or payroll state.
