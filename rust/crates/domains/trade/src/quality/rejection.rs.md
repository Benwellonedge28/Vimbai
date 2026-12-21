# Ownership

This file owns Record independently supplied commercial/quality rejection evidence and reason. The exact planned Trade entry `src/quality/rejection.rs` appears in the pinned [Trade master](../../TRADE-DESIGN.md#L1446) at line 1446. This is a proposed design contract, not an executable operation.

# Does not own

This file does not own the underlying mutation or decision of Catalogue, inspection and commercial acceptance owners. It does not issue payments, authorise clearance, adjudicate claims, perform accounting recognition, implement money arithmetic, or infer external effect from an opaque reference.

# Invariants

Retain the original scoped Trade record and owner reference, effective revision and observed outcome as separate facts. One line rejected; another line has no assessment; do not mark both rejected. Treat unknown or contradicted evidence as unresolved; don't overwrite an earlier observation with a later unrelated result.

# Integration

```text
scoped Trade record, exact source revision and supplied Catalogue, inspection and commercial acceptance owners evidence
    ↓
quality/rejection.rs documentary coordination interface
    ↓
Trade consumer's referenced, incomplete or qualified observation
```

Use a typed scope containing Book/tenant, trade/event identity, source record identity, source owner and version; return a documented evidence reference and completeness/discrepancy result rather than perform external actions. For monetary or quantity values, retain Common-owned currency/unit and exact typed values. The referenced owner remains the authority.

# Scalability

No semantic limit is imposed on legitimate quality/rejection.rs records. Process bounded pages, maintain original identifiers, and mark incomplete batches with stable continuation. No silent truncation or fixed global business limit.

# Determinism

Same scoped input, evidence revision and cutoff yield the same documented correspondence or unresolved result. Sort identity sets canonically; preserve semantic sequence and original source values. External observations require captured source and time, never ambient guesses.

# Resource safety

Use Safe Rust for eventual source implementation, bounded fixture memory and cooperative cancellation; no real instrument, provider call, protected payload or transaction is required for this isolated mock comparison. Release temporary fixture state; interruption cannot qualify a partially observed result.

# Errors

Distinguish missing required observation, scope mismatch, incompatible evidence revision, conflicting source results and exhausted resource budget. Return the affected scoped ID and explicit incomplete/unsupported state; don't silently resolve a conflict or synthesize authority.

# Serialization

Use versioned typed references and presence indicators; exact source IDs and revision, owner ID, scoped subject, observation status, source time and evidence reference survive round trips. Currency/quantity fields use canonical Common representation when applicable; zero, explicit null, invalid and unknown are distinct. Avoid embedding credentials, private documents or arbitrary provider response bodies.

# Testing

**Proposed; NotRun.** TRADE144-quality-rejection: One line rejected; another line has no assessment; do not mark both rejected. Repeat with identical scoped inputs and pinned evidence; compare exact semantic result, explicit missing evidence and retained original identity. No runtime acceptance, real external operation or owner approval is claimed.
