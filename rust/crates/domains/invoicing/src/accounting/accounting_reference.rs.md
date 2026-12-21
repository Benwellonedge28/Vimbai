<!-- Keep Accounting intent reference explicit; planned design only, no implementation claimed. -->

# Ownership

This file owns Stable cross-owner linkage.

# Does not own

This file does not own Creating journal.

# Invariants

Preserve original owner operation separate from invoice number.

# Integration

~~~text
Issued invoice
   ↓
Keep Accounting intent reference explicit
   ↓
Accounting lookup
~~~

# Scalability

Index original refs.

# Determinism

Pin epoch and digest.

# Resource safety

No new ID after loss.

# Errors

OutcomeUnknown.

# Serialization

Invoice and original intent keys.

# Testing

**Proposed; NotRun.** USD30 application receipt lost; original lookup only.
