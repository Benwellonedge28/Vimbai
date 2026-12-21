# Ownership

This file owns Referral descriptor and independently reported outcome interface inventory. The owning design declares this exact planned file. Direct owner-local child contracts: `referral_code.rs.md`, `referral_link.rs.md`, `attribution.rs.md`, `eligibility.rs.md`, `reward.rs.md`, `vesting.rs.md`, `reversal.rs.md`, `fraud_detection.rs.md`, `repository.rs.md`. See [owning design](../../MONETIZATION-DESIGN.md) line 1548. It specifies a planned module contract, not runtime behavior.

# Does not own

This file does not own Eligibility determination, fraud actions, reward, redemption, payment or activation. Independent authoritative components retain their responsibilities.

# Invariants

Import preserves independent eligibility, reward and reversal outcome types; descriptor alone creates no outcome.

# Integration

```text
Referral catalogue and outcome reference records
    ↓
referrals/mod.rs
    ↓
Commercial catalogue reader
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

Version the descriptive fields `referral_ref, catalogue_edition, outcome_ref, outcome_state` with source scope and explicit completeness. Preserve identity and historical editions; absent, unknown and confirmed status are distinct. Do not persist credentials or protected payloads.

# Testing

**Proposed acceptance (NotRun):** Toy referral descriptor R exists but reward outcome missing. Show R and unresolved reward; no referral action, eligibility grant or payment.

No runtime or owner-approval evidence is implied by this design prerequisite.
