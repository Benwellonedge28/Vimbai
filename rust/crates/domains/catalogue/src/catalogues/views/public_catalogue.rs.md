<!-- Catalogue contract: public catalogue; planned design only, no implementation claimed. -->

# Ownership

This file owns Project intentionally public listing fields.

# Does not own

This file does not own Permissions or publishing external services.

# Invariants

No text or protected metadata leaks from draft or revoked source

# Integration

~~~text
Qualified published edition and visibility decision
   ↓
Catalogue contract: public catalogue
   ↓
Published read view
~~~

# Scalability

Page only accepted public items

# Determinism

Version field allowlist

# Resource safety

Recheck visibility before returning cached payload

# Errors

Expired visibility denies result

# Serialization

Published edition and field-set version

# Testing

**Proposed; NotRun.** Revoke access after preparing publication and return no private metadata
