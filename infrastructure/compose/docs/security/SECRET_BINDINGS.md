# Ownership

**Proposed documentary resolution; actual implementation and acceptance NotRun.** This file owns the service/installation-level required-versus-optional external input-binding qualification; distinct from Docker build artifact secret exclusion and actual secret provisioning. Authority remains with Canonical secret provider and consuming application owner; Compose binds references. Exact planned location `infrastructure/compose/docs/security/SECRET_BINDINGS.md`; [pinned master](../../COMPOSE-DESIGN.md#L2954) line 2954 and contextual lines 1124–1171, 1196–1199.

Proposed decision: Use opaque external references only, preserve per-installation/service scope and the consuming application's declared compatible injection capability. Missing required binding or unsupported capability blocks production qualification; never substitute development defaults or infer that a mount works. This technical design projection derives from the already documented master constraints; no new owner-policy choice is asserted. Actual deployment decisions and evidence still require their authoritative owner.

This is a distinct owner-local document, linking rather than replacing these source contracts:

- [infrastructure/compose/contracts/SECRET-BINDING-CONTRACT.md](../../contracts/SECRET-BINDING-CONTRACT.md) — SHA-256 `23f2beda80970d6b8f086cf58aa25c4f0e09a4f6aec3eeefe810d6c77d985115`
- [infrastructure/compose/contracts/INSTALLATION-ISOLATION-CONTRACT.md](../../contracts/INSTALLATION-ISOLATION-CONTRACT.md) — SHA-256 `f4b4fb8727b81747544ab6538d9512a7950b3541eb40c3be3c3eb73ddb5e4bf7`
- [infrastructure/compose/tests/security/missing-secret.md](../../tests/security/missing-secret.md) — SHA-256 `8c3836027671cf3432c2aed7086e5469e5cc099d0d0a2eff972502c7260fe956`

# Does not own

This file does not own the actual mechanisms, provider state, protected credentials, actual authorization, operation execution, permission issuance, legal determinations or another component's domain semantics. The named owners report independent results. No active settings or source code are changed here.

# Invariants

Provider availability and consumer-supported binding are independent. A declared reference or binding does not establish that the application can use it. Preserve the original subject, scope, version and observation identity; separate proposal, approved policy (where applicable), reported result and independently qualified result. A missing observation cannot become success by omission or retry.

# Integration

```text
authoritative owner descriptor and independently scoped observation
    ↓
SECRET BINDINGS documentary projection
    ↓
qualified review record or explicit unknown/mismatch disposition
```

Logical input: Installation and service IDs, opaque required-input reference, declared required/optional class, provider availability evidence and consuming application capability observation. Output: exact subject/scope, compared revisions and per-reference completeness/result disposition, preserving source ownership and historical observations. The emitted record cannot authorize an operation.

# Scalability

No semantic limit is imposed on legitimate in-scope review records. Use explicit bounded review budgets and stable page continuation, with semantically meaningful unknown or partial results. Partial coverage does not qualify the entire profile.

# Determinism

Pin source identity, exact subject scope, policy/contract edition, approved comparison profile and externally supplied observation cut. Compare by stable scoped identity and preserve distinct historical results. A changed input or rule edition requires requalification.

# Resource safety

Use Safe Rust where eventual implementation is applicable, scoped metadata only and synthetic test fixtures. Preserve private data at its authoritative boundary; do not copy usable credentials, access tokens or private evidence. Release bounded review resources on cancellation, and do not mutate a provider, repository, runtime or external state.

# Errors

Distinguish absent required reference, unknown availability, incompatible consumer capability and wrong installation scope; no actual secret content is accepted. Never collapse unsupported, missing, mismatched, incomplete, failed or observed Pass into one label. Retain affected reference identities without exposing private material.

# Serialization

Use versioned typed owner/subject references and input edition, observation/result reference and explicit qualification state. Preserve missing versus unknown versus explicit negative result, with provenance and exact scope. Never serialize raw secrets or actual protected operation payloads.

# Testing

**Proposed; NotRun.** INFRA146-12: Synthetic required input ref R1 is available, but consumer capability for declared binding is NotRun. Service binding stays unqualified; no credential is read or injected. Check that repeated comparison of the same complete synthetic input preserves original identity and disposition; no active settings, actual provider action or security mechanism is executed. Runtime/operational qualification remains separate.
