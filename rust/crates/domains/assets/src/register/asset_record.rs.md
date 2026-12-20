<!-- Read asset registry independently; planned design only, no implementation claimed. -->

# Ownership

This file owns record snapshot with source-status references.

# Does not own

This file does not own Ledger durability and Accounting decisions.

# Invariants

Physical acceptance and acquired cost do not imply posting

# Integration

~~~text
Qualified asset intake
   ↓
Read asset registry independently
   ↓
Authorized asset search
~~~

# Scalability

Index scoped ID and paginate at consistent cut

# Determinism

Keep recognized asset and posting proofs as independent fields

# Resource safety

Do not expose unrelated provenance

# Errors

EvidenceMissing labels only absent posting proof

# Serialization

AssetId, register revision and optional durable receipt

# Testing

**Proposed; NotRun.** Accepted asset exists with posting unconfirmed even if journal text matches.
