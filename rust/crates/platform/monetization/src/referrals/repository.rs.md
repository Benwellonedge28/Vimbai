# Ownership

This file owns Read-only referral record storage boundary and scoped record descriptor. The owning design declares this exact planned file. See [owning design](../../MONETIZATION-DESIGN.md) line 1557. It specifies a planned module contract, not runtime behavior.

# Does not own

This file does not own Attribution, reward issuance, redemption, external storage execution or financial effects. Independent authoritative components retain their responsibilities.

# Invariants

History reader preserves distinct scoped reference/revision and incompleteness; no record is merged by display label or assumed to represent reward.

# Integration

```text
Referral owner record descriptor
    ↓
referrals/repository.rs
    ↓
Referral history reader
```

Consume only declared owner-local records and independently provided typed observations. No import-time or implicit external action.

# Scalability

No semantic limit is imposed on the number of eligible scoped records. Use configured page and work budgets; continuation preserves source scope, edition and completeness without treating partial results as complete.

# Determinism

For the same scoped references, source edition, reported outcome and completeness marker, produce the same descriptive result; ordering uses stable source references, never display labels or arrival order.

# Resource safety

Use safe Rust and bounded record handling. Do not expose protected payloads, invoke other owners, or repeat uncertain effects. Cancelled reads preserve previously confirmed records.

# Errors

Report missing or unsupported independent evidence as typed unresolved status; invalid descriptors are separate from incomplete reads. Never infer success from omission or expose protected details.

# Serialization

Version the descriptive fields `referral_ref, source_revision, record_ref, completeness_state` with source scope and explicit completeness. Preserve identity and historical editions; absent, unknown and confirmed status are distinct. Do not persist credentials or protected payloads.

# Testing

**Proposed acceptance (NotRun):** Toy referral histories R1 and R2 share label Z, and R2 has missing detail. Return both distinct references, R2 incomplete, no reward or writes.

No runtime or owner-approval evidence is implied by this design prerequisite.
