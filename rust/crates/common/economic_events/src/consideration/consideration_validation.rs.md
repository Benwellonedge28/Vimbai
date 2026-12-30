## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, a sale recorded as events before it is posted, needs none of it.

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
