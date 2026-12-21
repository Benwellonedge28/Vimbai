<!-- Separate original and adjusted gross semantics; planned design only, no implementation claimed. -->

# Ownership

This file owns map exact Money and approved term/time references.

# Does not own

This file does not own recalculating frozen pay or requesting settlement.

# Invariants

USD240 original plus USD20 requested adjustment retain separate source roles.

# Integration

~~~text
Qualified terms and payroll source refs
   ↓
Separate original and adjusted gross semantics
   ↓
Integration reader
~~~

# Scalability

Page exact scoped Money roles separately.

# Determinism

Pin denomination, period and original rate.

# Resource safety

Do not infer settled or posted from source labels.

# Errors

RoleMappingMismatch.

# Serialization

Serialize exact amount and separate adjustment ID.

# Testing

**Proposed; NotRun.** Mapping only proposed20 doesn't alter original240.
