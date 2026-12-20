<!-- Consideration leg qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns validating each priced or nonmonetary leg and matching scope.

# Does not own

This file does not own creating accounting value or authorizing payment.

# Invariants

Mixed units remain separately represented unless qualified owner valuation and basis are available. An accepted shape is not posting evidence.

# Integration

~~~text
Declared consideration legs and qualified owner facts
   ↓
Consideration leg qualification
   ↓
Economic event validator
~~~

# Scalability

Page required legs and surface missing independently.

# Determinism

Pin declared basis and evidence revisions.

# Resource safety

Do not infer values for missing inputs or trigger settlement.

# Errors

UnqualifiedValue, IncompatibleUnit and MissingLeg differ.

# Serialization

Store present/absent typed legs, exact values and optional qualified equivalence ref.

# Testing

**Proposed; NotRun.** USD12 and two units remain separate; no single total or posted state is emitted.
