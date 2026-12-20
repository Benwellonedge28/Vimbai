<!-- Effective date assertion for a qualified standard; planned design only, no implementation claimed. -->

# Ownership

This file owns binding purpose-specific effective date independently from published and adopted dates.

# Does not own

This file does not own deciding applicability or overwriting history.

# Invariants

Publication, adoption and application dates remain separate. Effective date alone never broadens scope.

# Integration

~~~text
Qualified authority lifecycle facts
   ↓
Effective date assertion for a qualified standard
   ↓
As-of standards views
~~~

# Scalability

Index scoped date bounds and edition IDs.

# Determinism

Pin recorded and effective dates.

# Resource safety

Withhold qualified status when issuer data incomplete.

# Errors

DateUnqualified and NotYetEffective differ.

# Serialization

Store lifecycle date types, source provenance and authorized scope.

# Testing

**Proposed; NotRun.** June published, July adopted, August effective remains not yet effective during July.
