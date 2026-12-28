This file is not built. The working `post_depreciation` action is in `src/lib.rs`; its rules and tests are in [lib.rs.md](../../../lib.rs.md) under "As built". Moving it here must keep them.

# Ownership

This file owns the Automation Hands documentary contract for a independent depreciation posting evidence reference. Exact planned file `rust/crates/application/automation-hands/src/actions/assets/depreciation/post_depreciation.rs` is listed in `rust/crates/application/automation-hands/AUTOMATION-HANDS-DESIGN.md` line 747. It describes the administrative intent or externally reported outcome only. Assets retains authority over its business record and result; this action adapter does not implement the operation or make an authoritative decision.

# Does not own

Automation Hands does not grant access, decide legal applicability, invoke external services, change the Assets source record, generate protected action commands, or commit financial effects. Domain Automation owns rule and occurrence lifecycle; Runtime owns scheduling and execution; application and business owners own effectful actions; Security and Tenancy independently govern authority; Accounting and Ledger Services/Ledger Core own financial recognition and commitment.

# Invariants

- Calculated schedule has no financial posting receipt. Required outcome: No posting qualified.
- The request intent, prepared candidate, original occurrence, source revision, returned owner outcome and independently qualified receipt are separate record references. No draft or acknowledgement represents a durable accepted effect.
- An unavailable source or result is a documented unknown; reference counts, equal amounts or coincident labels do not prove owner acceptance.

# Integration

```text
Automation occurrence and opaque approved owner-context references
    ↓
src/actions/assets/depreciation/post_depreciation.rs
    ↓
Assets documentary intent or outcome reference consumer
```

This binding expresses the evidence boundary only. The actual Assets operation, current scope, evaluation and permitted execution remain with the approved external owner contract. This design provides no instruction to dispatch, submit, approve or perform the operation.

# Scalability

No semantic limit is imposed on legitimate documentary intent and outcome references for independent depreciation posting evidence reference. Use bounded record projection and an explicit incomplete state when work budgets are exhausted; never discard unresolved references silently.

# Determinism

Pin original occurrence identity, source and context revisions, owner-result reference, scope, and documented receipt status. At equal inputs, the documentary outcome and limitations are equivalent; later revisions do not alter earlier history.

# Resource safety

Use safe Rust, bounded synthetic reference fixtures and authoritative Common exact Money and quantity representations where supplied. No live service access, personal data, credentials, confidential parameter contents or real economic operation is required. Diagnostics contain only necessary opaque references.

# Errors

Distinguish missing source, unrelated receipt, conflicting revisions, unresolved outcome and unavailable evidence. Incomplete or interrupted records retain the original identity and uncertainty. Do not fabricate success, rollback, permission, settlement or commitment.

# Serialization

Preserve record/occurrence identity, scope, action draft or recorded outcome kind, source edition, owner receipt reference and explicitly unknown or disputed state. Reuse approved typed record contracts, not a competing serializer. No action parameters or instructions are serialized by this documentary contract.

# Testing

Proposed EXT140-3360 (NotRun). Fixture: Calculated schedule has no financial posting receipt. Expected: No posting qualified. Inspect synthetic record identities, owner-evidence associations and resulting documentary status. No protected action, customer data, operational procedure or runtime acceptance has been executed.
