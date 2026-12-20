<!-- Preserve issuer, original observation identity and declared cut; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserve issuer, original observation identity and declared cut.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Row counts don't qualify swapped custodian references

# Integration

~~~text
Independent source records
   ↓
Preserve issuer, original observation identity and declared cut
   ↓
Migration review
~~~

# Scalability

Page scoped provenance evidence at a fixed cut with configured work limits

# Determinism

Pin provenance identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any provenance metadata; Safe Rust only

# Errors

Absent or incompatible provenance evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed provenance quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Restore with matching counts and wrong owners rejected
