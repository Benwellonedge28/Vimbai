<!-- Scenario and actual input separation; planned design only, no implementation claimed. -->

# Ownership

This file owns binding exact qualified estimate inputs to named scenario and assumptions.

# Does not own

This file does not own proving financial position, posting or paying.

# Invariants

Forecast input does not become actual even when equal to an observed value. Distinct base/downside scopes remain attributable.

# Integration

~~~text
Scenario input record and qualified evidence refs
   ↓
Scenario and actual input separation
   ↓
Advisory valuation model
~~~

# Scalability

Page explicit scenario components independently.

# Determinism

Freeze base/case identity and source cutoffs.

# Resource safety

Avoid exposing protected underlying asset facts across scenarios.

# Errors

MissingAssumption and InputScopeConflict differ.

# Serialization

Store scenario version, input source kind and exact nominal quantities.

# Testing

**Proposed; NotRun.** USD80 downside and USD100 base stay estimates and no journal is created.
