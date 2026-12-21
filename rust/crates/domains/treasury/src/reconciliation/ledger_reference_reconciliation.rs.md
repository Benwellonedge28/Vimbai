<!-- Verify original operation against actual Ledger evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact receipt match.

# Does not own

This file does not own Posting or rerunning journal.

# Invariants

Lookup same semantic identity, do not create duplicate cash record.

# Integration

~~~text
Treasury record and independent Ledger proof
   ↓
Verify original operation against actual Ledger evidence
   ↓
Audit view
~~~

# Scalability

Index original references.

# Determinism

Pin owner cut and digest.

# Resource safety

No retry under changed ID.

# Errors

OutcomeUnknown.

# Serialization

Original operation and result.

# Testing

**Proposed; NotRun.** Lost internal receipt resolves once without bank transfer.
