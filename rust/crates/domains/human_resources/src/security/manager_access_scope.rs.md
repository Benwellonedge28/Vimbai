<!-- Protected HR case scope; planned design only, no implementation claimed. -->

# Ownership

This file owns apply exact manager-view scope and approved purpose inputs.

# Does not own

This file does not own granting new access or deciding cases.

# Invariants

Pending allegation cannot be exposed through ordinary management role if dedicated viewing proof absent.

# Integration

~~~text
Current scoped view authority
   ↓
Protected HR case scope
   ↓
Private case query gate
~~~

# Scalability

Filter before result and count construction.

# Determinism

Use exact Book/case scope and role expiry.

# Resource safety

Response must not reveal case existence on deny.

# Errors

NotAuthorized.

# Serialization

Log internal reason and scoped policy reference only.

# Testing

**Proposed; NotRun.** Unauthorized manager sees no title or metadata.
