# Ownership

**Proposed documentary resolution; actual implementation and acceptance NotRun.** This file owns the execution-documentation review view joining exact operation descriptor, intended environment/target, side-effect classification and independently supplied scoped approval evidence, not actual approval requests or operational execution. Authority remains with Named operation owner and external approval authority; scripts coordinate evidence only. Exact planned location `scripts/docs/execution/APPROVAL.md`; [pinned master](../../SCRIPTS-DESIGN.md#L3305) line 3305 and contextual lines 869–873, 884–904, 2963–2975, 3028.

Proposed decision: Recommend fail-closed handling for protected operations: require owner-approved current evidence bound to original operation ID, exact target/effect scope and revision. Validate prerequisites and classification independently; changed target, scope or revision needs fresh owner decision. No automated emergency exception, destructive action or implied approval from a descriptor. Explicit owner approval is required for the proposed normative policy and any actual provider or operational change.

This is a distinct owner-local document, linking rather than replacing these source contracts:

- [scripts/contracts/APPROVAL-CONTRACT.md](../../contracts/APPROVAL-CONTRACT.md) — SHA-256 `fa4697e2e92c3ba2c7b989dc814d947b9479529af41df3c43ffb58bd89301ad2`
- [scripts/docs/execution/OPERATION-LIFECYCLE.md](OPERATION-LIFECYCLE.md) — SHA-256 `eefb8dd33a14f98d6e37a9fb0cfb9da5129a14c4074d30435ad61bc314c0e86c`
- [scripts/docs/execution/ERROR-HANDLING.md](ERROR-HANDLING.md) — SHA-256 `9d7c4dec9e143c2f9ddf09160dfabe5ebdb0bf67d7b3571f1eb24e93fe3b1604`

# Does not own

This file does not own the actual mechanisms, provider state, protected credentials, actual authorization, operation execution, permission issuance, legal determinations or another component's domain semantics. The named owners report independent results. No active settings or source code are changed here.

# Invariants

Request, qualified approval and actual result are separate. A prior or differently scoped approval cannot qualify current request. Preserve the original subject, scope, version and observation identity; separate proposal, approved policy (where applicable), reported result and independently qualified result. A missing observation cannot become success by omission or retry.

# Integration

```text
authoritative owner descriptor and independently scoped observation
    ↓
APPROVAL documentary projection
    ↓
qualified review record or explicit unknown/mismatch disposition
```

Logical input: Original operation ID, exact target/environment and operation revision, side-effect/approval requirement descriptors, external approval reference/status/scope/validity and observed operation result. Output: exact subject/scope, compared revisions and per-reference completeness/result disposition, preserving source ownership and historical observations. The emitted record cannot authorize an operation.

# Scalability

No semantic limit is imposed on legitimate in-scope review records. Use explicit bounded review budgets and stable page continuation, with semantically meaningful unknown or partial results. Partial coverage does not qualify the entire profile.

# Determinism

Pin source identity, exact subject scope, policy/contract edition, approved comparison profile and externally supplied observation cut. Compare by stable scoped identity and preserve distinct historical results. A changed input or rule edition requires requalification.

# Resource safety

Use Safe Rust where eventual implementation is applicable, scoped metadata only and synthetic test fixtures. Preserve private data at its authoritative boundary; do not copy usable credentials, access tokens or private evidence. Release bounded review resources on cancellation, and do not mutate a provider, repository, runtime or external state.

# Errors

Missing or stale approval yields authority unavailable; target mismatch or unknown effect remains distinct. No actual invocation or new operation ID is generated. Never collapse unsupported, missing, mismatched, incomplete, failed or observed Pass into one label. Retain affected reference identities without exposing private material.

# Serialization

Use versioned typed owner/subject references and input edition, observation/result reference and explicit qualification state. Preserve missing versus unknown versus explicit negative result, with provenance and exact scope. Never serialize raw secrets or actual protected operation payloads.

# Testing

**Proposed; NotRun.** INFRA146-18: Synthetic operation O1 requires approval for target T1; supplied approval references target T2 and older revision. Report scope/version mismatch and no qualified execution evidence; preserve O1. Check that repeated comparison of the same complete synthetic input preserves original identity and disposition; no active settings, actual provider action or security mechanism is executed. Runtime/operational qualification remains separate.
