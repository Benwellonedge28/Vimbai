<!-- Qualify exact receiving party; planned design only, no implementation claimed. -->

# Ownership

This file owns validate identified party and authority on partial handover.

# Does not own

This file does not own transferring ownership.

# Invariants

Two receipts qualify two items; third conditional remains unresolved despite same receiver label.

# Integration

~~~text
Verified receiving party and item acceptance receipts
   ↓
Qualify exact receiving party
   ↓
Handover scope validation
~~~

# Scalability

Lookup authorized recipient per item.

# Determinism

Match party/Book/interval and current grant.

# Resource safety

No automatic acceptance from carrier reference.

# Errors

ReceiverEvidenceMismatch.

# Serialization

Store original opaque party and qualifying receipts.

# Testing

**Proposed; NotRun.** Use same-name actor wrong Book; no completion.
