# Ownership

**Proposed documentary resolution; actual implementation and acceptance NotRun.** This file owns the build-time and release-artifact secret-exclusion qualification record; not actual secret provisioning, runtime binding or credential rotation. Authority remains with Docker image/build owner and approved secret provider; Compose runtime binding separate. Exact planned location `infrastructure/docker/docs/security/SECRET_MANAGEMENT.md`; [pinned master](../../DOCKER-DESIGN.md#L2525) line 2525 and contextual lines 1148–1172.

Proposed decision: Prohibit release-image embedded credentials and ordinary argument pathways that risk exposure in artifact metadata, history or cache; require externally provided opaque qualification evidence for exact build and immutable digest. Runtime required inputs stay with deployment/application binding; no missing production secret may substitute a development default. This technical design projection derives from the already documented master constraints; no new owner-policy choice is asserted. Actual deployment decisions and evidence still require their authoritative owner.

This is a distinct owner-local document, linking rather than replacing these source contracts:

- [infrastructure/docker/contracts/IMAGE-SECURITY-CONTRACT.md](../../contracts/IMAGE-SECURITY-CONTRACT.md) — SHA-256 `4e2f842bfd2bfd1b162791292a191dfb0cc05bab83a0ef44579a0d727e9b2feb`
- [infrastructure/docker/tests/security/embedded-secret-refusal.md](../../tests/security/embedded-secret-refusal.md) — SHA-256 `49514f8c1e0cb73af15b2d03526ee21802ad7457dd83bbe15c3fb8852f1924d5`
- [infrastructure/compose/contracts/SECRET-BINDING-CONTRACT.md](../../../compose/contracts/SECRET-BINDING-CONTRACT.md) — SHA-256 `23f2beda80970d6b8f086cf58aa25c4f0e09a4f6aec3eeefe810d6c77d985115`

# Does not own

This file does not own the actual mechanisms, provider state, protected credentials, actual authorization, operation execution, permission issuance, legal determinations or another component's domain semantics. The named owners report independent results. No active settings or source code are changed here.

# Invariants

A reference to externally supplied build input does not prove the image is free of embedded secret material. Artifact exclusion and runtime binding availability are independent. Preserve the original subject, scope, version and observation identity; separate proposal, approved policy (where applicable), reported result and independently qualified result. A missing observation cannot become success by omission or retry.

# Integration

```text
authoritative owner descriptor and independently scoped observation
    ↓
SECRET MANAGEMENT documentary projection
    ↓
qualified review record or explicit unknown/mismatch disposition
```

Logical input: Build and artifact identity, approved declaration revision, opaque build-input reference class, independent artifact secret-exclusion assessment result, runtime binding reference. Output: exact subject/scope, compared revisions and per-reference completeness/result disposition, preserving source ownership and historical observations. The emitted record cannot authorize an operation.

# Scalability

No semantic limit is imposed on legitimate in-scope review records. Use explicit bounded review budgets and stable page continuation, with semantically meaningful unknown or partial results. Partial coverage does not qualify the entire profile.

# Determinism

Pin source identity, exact subject scope, policy/contract edition, approved comparison profile and externally supplied observation cut. Compare by stable scoped identity and preserve distinct historical results. A changed input or rule edition requires requalification.

# Resource safety

Use Safe Rust where eventual implementation is applicable, scoped metadata only and synthetic test fixtures. Preserve private data at its authoritative boundary; do not copy usable credentials, access tokens or private evidence. Release bounded review resources on cancellation, and do not mutate a provider, repository, runtime or external state.

# Errors

No artifact exclusion assessment or unfavorable finding leaves image unqualified; redact protected findings and do not include secret bytes. Never collapse unsupported, missing, mismatched, incomplete, failed or observed Pass into one label. Retain affected reference identities without exposing private material.

# Serialization

Use versioned typed owner/subject references and input edition, observation/result reference and explicit qualification state. Preserve missing versus unknown versus explicit negative result, with provenance and exact scope. Never serialize raw secrets or actual protected operation payloads.

# Testing

**Proposed; NotRun.** INFRA146-16: Synthetic build B1 reports use of an external input ref; artifact secret-exclusion check is NotRun. Image qualification remains incomplete even if runtime binding evidence is Pass. Check that repeated comparison of the same complete synthetic input preserves original identity and disposition; no active settings, actual provider action or security mechanism is executed. Runtime/operational qualification remains separate.
