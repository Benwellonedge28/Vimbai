# Ownership

**Proposed documentary resolution; actual implementation and acceptance NotRun.** This file owns the proposed certification decision criteria tied to exact assessed implementation, profile and independently qualified observable behavior; not certification issuance, legal accreditation or feature testing. Authority remains with Contract owner and owner-designated independent conformance certification authority. Exact planned location `contracts/conformance/certification/certification-policy.md`; [pinned master](../../CONTRACTS-DESIGN.md#L2284) line 2284 and contextual lines 2259–2291.

Proposed decision: Recommend certification only when each applicable required criterion has observed Pass evidence on the exact implementation/profile revision and the designated independent authority records approval. Parse success, Unsupported, Failed, NotRun, missing evidence and stale evidence never substitute for Pass. Any assessed input change invalidates applicable qualification; historical evidence remains traceable. Explicit owner approval is required for the proposed normative policy and any actual provider or operational change.

This is a distinct owner-local document, linking rather than replacing these source contracts:

- [contracts/conformance/certification/evidence-requirements.md](evidence-requirements.md) — SHA-256 `07a712e4f474469bb9ea9bfaad25fead34aaacb475572438d9f76805ca66514f`
- [contracts/conformance/certification/invalidation.md](invalidation.md) — SHA-256 `5ec4c335a753961dd8367b0e6f714ce2c3b9b98948d04a52b544fe18af299598`
- [contracts/conformance/CONFORMANCE-CONTRACT.md](../CONFORMANCE-CONTRACT.md) — SHA-256 `20865dcbc2b21f9c644aea8e54c93f1141f7af1cc0144b6685ae84867bba5b37`

# Does not own

This file does not own the actual mechanisms, provider state, protected credentials, actual authorization, operation execution, permission issuance, legal determinations or another component's domain semantics. The named owners report independent results. No active settings or source code are changed here.

# Invariants

Completeness and actual behavioral evidence must precede certification; expected/proposed tests are not observed outcomes. Schema parse success alone cannot qualify. Preserve the original subject, scope, version and observation identity; separate proposal, approved policy (where applicable), reported result and independently qualified result. A missing observation cannot become success by omission or retry.

# Integration

```text
authoritative owner descriptor and independently scoped observation
    ↓
certification policy documentary projection
    ↓
qualified review record or explicit unknown/mismatch disposition
```

Logical input: Assessed subject identity/digest, contract/profile revision, applicable requirement set, observed outcome references per criterion, explicit authoritative certification decision reference. Output: exact subject/scope, compared revisions and per-reference completeness/result disposition, preserving source ownership and historical observations. The emitted record cannot authorize an operation.

# Scalability

No semantic limit is imposed on legitimate in-scope review records. Use explicit bounded review budgets and stable page continuation, with semantically meaningful unknown or partial results. Partial coverage does not qualify the entire profile.

# Determinism

Pin source identity, exact subject scope, policy/contract edition, approved comparison profile and externally supplied observation cut. Compare by stable scoped identity and preserve distinct historical results. A changed input or rule edition requires requalification.

# Resource safety

Use Safe Rust where eventual implementation is applicable, scoped metadata only and synthetic test fixtures. Preserve private data at its authoritative boundary; do not copy usable credentials, access tokens or private evidence. Release bounded review resources on cancellation, and do not mutate a provider, repository, runtime or external state.

# Errors

Distinguish incomplete evidence, failed criterion, unsupported applicability and changed input; refuse certification claims until evidence and owner authority qualify. Never collapse unsupported, missing, mismatched, incomplete, failed or observed Pass into one label. Retain affected reference identities without exposing private material.

# Serialization

Use versioned typed owner/subject references and input edition, observation/result reference and explicit qualification state. Preserve missing versus unknown versus explicit negative result, with provenance and exact scope. Never serialize raw secrets or actual protected operation payloads.

# Testing

**Proposed; NotRun.** INFRA146-17: Synthetic profile contains 3 applicable requirements; two observed Pass, one NotRun, parser success. Certification remains unqualified despite syntactic validity and no authority decision is issued. Check that repeated comparison of the same complete synthetic input preserves original identity and disposition; no active settings, actual provider action or security mechanism is executed. Runtime/operational qualification remains separate.
