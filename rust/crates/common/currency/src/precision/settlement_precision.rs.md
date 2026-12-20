<!-- Settlement precision qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns recording permitted settlement increment evidence for the exact currency scope.

# Does not own

This file does not own settling, posting or deriving rules from display.

# Invariants

Settlement precision requires an independently accepted policy and cannot be inferred from display precision or supported storage.

# Integration

~~~text
Qualified settlement policy references
   ↓
Settlement precision qualification
   ↓
Financial assessment adapter
~~~

# Scalability

Resolve exact rule per scope and purpose.

# Determinism

Pin policy edition, time and scoped currency.

# Resource safety

Do not initiate cash movement or round before authorization.

# Errors

MissingSettlementRule and UnsupportedIncrement differ.

# Serialization

Preserve declared increment, scope, basis and approval ref.

# Testing

**Proposed; NotRun.** Two-decimal display alone does not authorize settlement rounding of 123.450001.
