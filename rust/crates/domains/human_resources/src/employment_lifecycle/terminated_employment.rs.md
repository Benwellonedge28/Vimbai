<!-- Qualified exit history retained; planned design only, no implementation claimed. -->

# Ownership

This file owns project verified effective exit only with source receipt.

# Does not own

This file does not own authorizing settlement or access revocation.

# Invariants

Announced future date and actual confirmed termination are separate; preserve past working records.

# Integration

~~~text
Confirmed separation proof and original employment timeline
   ↓
Qualified exit history retained
   ↓
End-state history
~~~

# Scalability

Page historic episodes by exact employment ID.

# Determinism

Pin effective exit date and applicable revision.

# Resource safety

No implicit posting or payout from closure.

# Errors

ExitProofMissing.

# Serialization

Retain original and exit evidence roles.

# Testing

**Proposed; NotRun.** Before proof no closed status; confirmed exit doesn't imply settled.
