<!-- Build projected balance from dated flows; planned design only, no implementation claimed. -->

# Ownership

This file owns Scenario-by-period result.

# Does not own

This file does not own Recognizing cash or debt.

# Invariants

Apply qualified modeled inflows only to future scenario rows.

# Integration

~~~text
Frozen forecast inputs
   ↓
Build projected balance from dated flows
   ↓
Planning
~~~

# Scalability

Stream ordered buckets.

# Determinism

Pin exact native Money.

# Resource safety

No update of available cash.

# Errors

CoverageIncomplete.

# Serialization

Opening actual and modeled components.

# Testing

**Proposed; NotRun.** Expected20 increases only future projection.
