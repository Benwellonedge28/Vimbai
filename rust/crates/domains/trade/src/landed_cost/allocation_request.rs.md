<!-- Request costing allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns Submit qualified immutable cost input set to Costing.

# Does not own

This file does not own Allocation math or posting.

# Invariants

Approved allocation evidence is separate from request or timeout

# Integration

~~~text
Scoped trade proof and eligible component refs
   ↓
Request costing allocation
   ↓
Costing authority
~~~

# Scalability

Use paged component ref digest and receipt lookup

# Determinism

Resume exact operation and inputs

# Resource safety

Reject incompatible axes before submit

# Errors

Unavailable remains unresolved

# Serialization

Original OperationId and canonical evidence set

# Testing

**Proposed; NotRun.** Lost reply resolves original qualified output once
