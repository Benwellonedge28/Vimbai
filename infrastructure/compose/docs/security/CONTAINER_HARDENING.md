# Ownership

**Proposed documentary resolution; actual implementation and acceptance NotRun.** This file owns the installation-level binding of declared runtime-hardening profile to independently supplied image capability and per-service runtime conformance evidence, not image build or enforcement implementation. Authority remains with Compose deployment owner, canonical Security and Docker image owner. Exact planned location `infrastructure/compose/docs/security/CONTAINER_HARDENING.md`; [pinned master](../../COMPOSE-DESIGN.md#L2953) line 2953 and contextual lines 1104–1122.

Proposed decision: Apply the master's production controls to ordinary application containers: no ordinary privileged/host-network/runtime-socket access, restricted root use, no unnecessary capabilities, compatible read-only filesystem and explicitly authorized mounts, bounded/redacted logging. Require exact image and runtime profile conformance; exceptions are owner-justified and separately qualified. This technical design projection derives from the already documented master constraints; no new owner-policy choice is asserted. Actual deployment decisions and evidence still require their authoritative owner.

This is a distinct owner-local document, linking rather than replacing these source contracts:

- [infrastructure/compose/contracts/COMPOSE-SECURITY-CONTRACT.md](../../contracts/COMPOSE-SECURITY-CONTRACT.md) — SHA-256 `fe579e033e1f7657dcfa17da495e75353dc0b2cdbec24abdd2ed8a997ea62433`
- [infrastructure/docker/contracts/IMAGE-SECURITY-CONTRACT.md](../../../docker/contracts/IMAGE-SECURITY-CONTRACT.md) — SHA-256 `4e2f842bfd2bfd1b162791292a191dfb0cc05bab83a0ef44579a0d727e9b2feb`
- [infrastructure/docker/contracts/CONTAINER-ISOLATION-CONTRACT.md](../../../docker/contracts/CONTAINER-ISOLATION-CONTRACT.md) — SHA-256 `d317178f79d5033a436ad201679451ec1bf0fe75be0daaba55fa47fd1042646e`

# Does not own

This file does not own the actual mechanisms, provider state, protected credentials, actual authorization, operation execution, permission issuance, legal determinations or another component's domain semantics. The named owners report independent results. No active settings or source code are changed here.

# Invariants

An image capable of supporting a control or desired Compose descriptor does not prove the running profile satisfies it. No unsupported or NotRun control is counted as Pass. Preserve the original subject, scope, version and observation identity; separate proposal, approved policy (where applicable), reported result and independently qualified result. A missing observation cannot become success by omission or retry.

# Integration

```text
authoritative owner descriptor and independently scoped observation
    ↓
CONTAINER HARDENING documentary projection
    ↓
qualified review record or explicit unknown/mismatch disposition
```

Logical input: Installation, service and image digest reference; approved runtime-hardening profile revision; Docker capability observation; per-control runtime evidence result. Output: exact subject/scope, compared revisions and per-reference completeness/result disposition, preserving source ownership and historical observations. The emitted record cannot authorize an operation.

# Scalability

No semantic limit is imposed on legitimate in-scope review records. Use explicit bounded review budgets and stable page continuation, with semantically meaningful unknown or partial results. Partial coverage does not qualify the entire profile.

# Determinism

Pin source identity, exact subject scope, policy/contract edition, approved comparison profile and externally supplied observation cut. Compare by stable scoped identity and preserve distinct historical results. A changed input or rule edition requires requalification.

# Resource safety

Use Safe Rust where eventual implementation is applicable, scoped metadata only and synthetic test fixtures. Preserve private data at its authoritative boundary; do not copy usable credentials, access tokens or private evidence. Release bounded review resources on cancellation, and do not mutate a provider, repository, runtime or external state.

# Errors

Mismatched image/profile edition, absent required control observation, or an unapproved exception leaves runtime qualification incomplete or failed. Never collapse unsupported, missing, mismatched, incomplete, failed or observed Pass into one label. Retain affected reference identities without exposing private material.

# Serialization

Use versioned typed owner/subject references and input edition, observation/result reference and explicit qualification state. Preserve missing versus unknown versus explicit negative result, with provenance and exact scope. Never serialize raw secrets or actual protected operation payloads.

# Testing

**Proposed; NotRun.** INFRA146-08: Synthetic service S1 has correct image provenance and desired hardening profile; required runtime result for mount authorization is NotRun. Overall profile remains unqualified; no runtime action is attempted. Check that repeated comparison of the same complete synthetic input preserves original identity and disposition; no active settings, actual provider action or security mechanism is executed. Runtime/operational qualification remains separate.
