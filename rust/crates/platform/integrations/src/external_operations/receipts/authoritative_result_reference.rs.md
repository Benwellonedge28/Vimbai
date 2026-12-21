<!-- Owner receipt for qualified operation result; planned design only, no implementation claimed. -->

# Ownership

This file owns linking authorized owner-issued evidence to reported external effect.

# Does not own

This file does not own performing a posting or treating legacy success as evidence.

# Invariants

Legacy label cannot qualify posted without matching Ledger Services receipt.

# Integration

~~~text
Candidate result and owner receipt reference
   ↓
Owner receipt for qualified operation result
   ↓
Qualified API result
~~~

# Scalability

Use exact scoped lookups.

# Determinism

Pin effect class, original operation and owner evidence.

# Resource safety

Do not create side effects or read beyond scope.

# Errors

OwnerEvidenceMissing and Conflicting are not posted.

# Serialization

Keep legacy label and qualified evidence independent.

# Testing

**Proposed; NotRun.** Canned success without receipt never appears as posted.
