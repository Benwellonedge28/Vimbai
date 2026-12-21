# Ownership

This file owns Read-only sponsorship agreement record descriptor and history boundary. The owning design declares this exact planned file. See [owning design](../../MONETIZATION-DESIGN.md) line 1573. It specifies a planned module contract, not runtime behavior.

# Does not own

This file does not own Authorizing sponsorship, account access, subscription activation, payment or agreement mutation. Independent authoritative components retain their responsibilities.

# Invariants

Agreement references preserve scope and distinct revisions; sponsor relationship alone does not disclose beneficiary content or establish activation.

# Integration

```text
Sponsorship owner record metadata
    ↓
sponsorship/repository.rs
    ↓
Sponsorship catalogue reader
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

Version the descriptive fields `agreement_ref, book_ref, revision, source_status` with source scope and explicit completeness. Preserve identity and historical editions; absent, unknown and confirmed status are distinct. Do not persist credentials or protected payloads.

# Testing

**Proposed acceptance (NotRun):** Toy sponsorship record S references Book B but no activation result. Return scoped agreement reference and unknown activation, omit synthetic beneficiary private note, no write.

No runtime or owner-approval evidence is implied by this design prerequisite.
