<!-- Offline provisional policy; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative staging and replay constraints.

# Does not own

This file does not own remote command dispatch.

# Invariants

Queued evidence stays provisional until current review.

# Integration

~~~text
Offline work evidence
   ↓
Offline provisional policy
   ↓
Current owner admission
~~~

# Scalability

Process chunks by scoped original identities.

# Determinism

Retry original operation and known cut.

# Resource safety

Never retry unknown effect with fresh ID.

# Errors

NeedsRequalification, UnknownOutcome.

# Serialization

Store local draft and durable receipt as different variants.

# Testing

**Proposed; NotRun.** Restart after reply loss and show same committed receipt.
