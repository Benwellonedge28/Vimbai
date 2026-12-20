<!-- Catalogue contract: attribute value; planned design only, no implementation claimed. -->

# Ownership

This file owns Validate staged typed values.

# Does not own

This file does not own Publication or interpreted defaults.

# Invariants

Absent, explicit null and configured default have distinct meaning

# Integration

~~~text
Definition edition and source value proof
   ↓
Catalogue contract: attribute value
   ↓
Catalogue import
~~~

# Scalability

Batch limited by projected size and scope

# Determinism

Preserve canonical typed units

# Resource safety

Do not silently coerce unknown values

# Errors

Unsupported type stays quarantined

# Serialization

Value kind, source proof and schema edition

# Testing

**Proposed; NotRun.** Replay identical row after lost reply; changed semantic digest fails
