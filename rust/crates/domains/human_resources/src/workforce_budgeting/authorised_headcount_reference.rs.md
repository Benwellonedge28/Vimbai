<!-- Qualified planned headcount basis; planned design only, no implementation claimed. -->

# Ownership

This file owns track authorized planning denominator and observed qualified appointments.

# Does not own

This file does not own issuing staffing actions or taking adverse action.

# Invariants

11 forecast and nine appointments yield separate plan/observed roles and gap2, attendance absence not inferred.

# Integration

~~~text
Qualified forecast, appointments and covered scope
   ↓
Qualified planned headcount basis
   ↓
Department planning
~~~

# Scalability

Page disjoint personnel scopes.

# Determinism

Pin period, role and unit.

# Resource safety

Don't assume missing attendance means absence.

# Errors

PlanningCoverageGap.

# Serialization

Keep planned and covered numerators and basis ref.

# Testing

**Proposed; NotRun.** Fixture reports nine and projected gap two, no HR effect.
