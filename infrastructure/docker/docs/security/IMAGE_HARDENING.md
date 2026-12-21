# Ownership

**Proposed documentary resolution; actual implementation and acceptance NotRun.** This file owns the image-build hardening readiness and compatibility projection keyed by exact digest/platform, distinct from observed service runtime hardening. Authority remains with Docker image/build owner; execution Security controls owned by deployment/runtime. Exact planned location `infrastructure/docker/docs/security/IMAGE_HARDENING.md`; [pinned master](../../DOCKER-DESIGN.md#L2524) line 2524 and contextual lines 1124–1146.

Proposed decision: Require the image to support the master's applicable runtime-hardening constraints; prohibit embedded secret material and unjustified extra tooling or device/privilege requirements. Image build evidence and runtime enforcement evidence are separately assessed. Do not mandate one provider implementation. This technical design projection derives from the already documented master constraints; no new owner-policy choice is asserted. Actual deployment decisions and evidence still require their authoritative owner.

This is a distinct owner-local document, linking rather than replacing these source contracts:

- [infrastructure/docker/contracts/IMAGE-SECURITY-CONTRACT.md](../../contracts/IMAGE-SECURITY-CONTRACT.md) — SHA-256 `4e2f842bfd2bfd1b162791292a191dfb0cc05bab83a0ef44579a0d727e9b2feb`
- [infrastructure/docker/contracts/CONTAINER-ISOLATION-CONTRACT.md](../../contracts/CONTAINER-ISOLATION-CONTRACT.md) — SHA-256 `d317178f79d5033a436ad201679451ec1bf0fe75be0daaba55fa47fd1042646e`
- [infrastructure/docker/tests/security/unexpected-capabilities.md](../../tests/security/unexpected-capabilities.md) — SHA-256 `4d0883e1ab8aa69bc274854c2716bcbe85a40e80451da80bbc5c862593737e13`

# Does not own

This file does not own the actual mechanisms, provider state, protected credentials, actual authorization, operation execution, permission issuance, legal determinations or another component's domain semantics. The named owners report independent results. No active settings or source code are changed here.

# Invariants

Successful build and image compatibility do not prove running controls. A changed platform/digest requires matching new evidence. Preserve the original subject, scope, version and observation identity; separate proposal, approved policy (where applicable), reported result and independently qualified result. A missing observation cannot become success by omission or retry.

# Integration

```text
authoritative owner descriptor and independently scoped observation
    ↓
IMAGE HARDENING documentary projection
    ↓
qualified review record or explicit unknown/mismatch disposition
```

Logical input: Immutable image digest, platform and build input revision, declared hardening compatibility descriptors, independently supplied image artifact assessment results and runtime profile reference. Output: exact subject/scope, compared revisions and per-reference completeness/result disposition, preserving source ownership and historical observations. The emitted record cannot authorize an operation.

# Scalability

No semantic limit is imposed on legitimate in-scope review records. Use explicit bounded review budgets and stable page continuation, with semantically meaningful unknown or partial results. Partial coverage does not qualify the entire profile.

# Determinism

Pin source identity, exact subject scope, policy/contract edition, approved comparison profile and externally supplied observation cut. Compare by stable scoped identity and preserve distinct historical results. A changed input or rule edition requires requalification.

# Resource safety

Use Safe Rust where eventual implementation is applicable, scoped metadata only and synthetic test fixtures. Preserve private data at its authoritative boundary; do not copy usable credentials, access tokens or private evidence. Release bounded review resources on cancellation, and do not mutate a provider, repository, runtime or external state.

# Errors

Unqualified required build-control result, unexpected artifact content evidence, or digest mismatch prevents image readiness. Never collapse unsupported, missing, mismatched, incomplete, failed or observed Pass into one label. Retain affected reference identities without exposing private material.

# Serialization

Use versioned typed owner/subject references and input edition, observation/result reference and explicit qualification state. Preserve missing versus unknown versus explicit negative result, with provenance and exact scope. Never serialize raw secrets or actual protected operation payloads.

# Testing

**Proposed; NotRun.** INFRA146-14: Synthetic image D1 has all build checks Pass but runtime observation is NotRun. Mark image-side review complete only; container production profile remains unqualified. Check that repeated comparison of the same complete synthetic input preserves original identity and disposition; no active settings, actual provider action or security mechanism is executed. Runtime/operational qualification remains separate.
