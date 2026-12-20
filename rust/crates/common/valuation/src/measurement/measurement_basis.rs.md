<!-- Measurement basis qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns checking an intended valuation basis against exact unit and approved definition.

# Does not own

This file does not own publishing prices or recognizing financial effects.

# Invariants

A valid numeric quote cannot cross a unit basis without explicit compatible owner evidence.

# Integration

~~~text
Valuation request, qualified quote, unit basis
   ↓
Measurement basis qualification
   ↓
Measurement admissibility
~~~

# Scalability

Page proof by scoped subject and basis.

# Determinism

Pin unit, grade and evidence revisions.

# Resource safety

Leave existing measurement untouched on mismatch.

# Errors

UnsupportedBasis, QuoteUnitMismatch and UnknownMapping differ.

# Serialization

Store exact original unit and offered quote basis plus qualification status.

# Testing

**Proposed; NotRun.** Tagged stock per carton and quote per kilogram cannot qualify without owner conversion.
