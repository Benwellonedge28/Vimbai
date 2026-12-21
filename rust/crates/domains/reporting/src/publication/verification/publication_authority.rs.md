<!-- Exact edition authority at issuance; planned design only, no implementation claimed. -->

# Ownership

This file owns binding current publication authority to precise edition and approved audience.

# Does not own

This file does not own issuing access grants or transmitting reports.

# Invariants

Changed edition or audience needs new authority; old published edition remains independent.

# Integration

~~~text
Approved edition and current decision
   ↓
Exact edition authority at issuance
   ↓
Publication issuance
~~~

# Scalability

Fetch exact edition and decision rather than scan other recipients.

# Determinism

Pin content and current policy decision used for issuance.

# Resource safety

Fail closed before publishing on stale or inaccessible evidence.

# Errors

ApprovalEditionMismatch and PublicationAuthorityUnavailable differ.

# Serialization

Persist edition, purpose, audience and decision ref.

# Testing

**Proposed; NotRun.** Approval of R1 cannot issue edited R2; permitted historical readers keep R1.
