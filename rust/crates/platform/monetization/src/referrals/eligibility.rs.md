# Ownership

This file owns Read-side descriptive referral eligibility outcome reference. The owning design declares this exact planned file. See [owning design](../../MONETIZATION-DESIGN.md) line 1552. It specifies a planned module contract, not runtime behavior.

# Does not own

This file does not own Determining eligibility, approving rewards, fraud investigation, payment or activation. Independent authoritative components retain their responsibilities.

# Invariants

A referral descriptor is not eligibility evidence; absent independent policy outcome stays unresolved with no inferred reward or activation.

# Integration

```text
Independent referral policy outcome reference
    ↓
referrals/eligibility.rs
    ↓
Referral catalogue reader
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

Version the descriptive fields `referral_ref, policy_edition, result_ref, outcome_state` with source scope and explicit completeness. Preserve identity and historical editions; absent, unknown and confirmed status are distinct. Do not persist credentials or protected payloads.

# Testing

**Proposed acceptance (NotRun):** Toy descriptor R matches catalogue E1; policy result from E0 only. Display R and Unknown current eligibility, no reward record or entitlement mutation.

No runtime or owner-approval evidence is implied by this design prerequisite.
