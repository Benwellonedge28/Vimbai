# Ownership

**Proposed documentary resolution; actual implementation and acceptance NotRun.** This file owns the digest/platform-bound signature/trust-result and provenance qualification projection; not signing, key management or cryptographic verification implementation. Authority remains with Owner-approved signing/trust authority and Docker artifact publisher; canonical cryptographic tooling. Exact planned location `infrastructure/docker/docs/security/IMAGE_SIGNING.md`; [pinned master](../../DOCKER-DESIGN.md#L2528) line 2528 and contextual lines 1174–1206, 1942–1968.

Proposed decision: Use owner-approved existing cryptographic tooling and explicit publisher trust policy. Record verifiable publisher/provenance result against exact immutable image digest; reject stale/unqualified evidence. Signature validity does not prove application correctness or absence of vulnerabilities. Actual trust roots, signer roles and rotation decisions remain owner-approved. Explicit owner approval is required for the proposed normative policy and any actual provider or operational change.

This is a distinct owner-local document, linking rather than replacing these source contracts:

- [infrastructure/docker/contracts/IMAGE-SIGNING-CONTRACT.md](../../contracts/IMAGE-SIGNING-CONTRACT.md) — SHA-256 `08819bb1d158a0de586b9fab3d20b41f7a29f3fd61b2f834cedf48adc458740e`
- [infrastructure/docker/docs/security/SUPPLY_CHAIN_SECURITY.md](SUPPLY_CHAIN_SECURITY.md) — SHA-256 `9480f5c00083407206f57a5b55ca943c1d3468ecbc02c575407f75f208f826a0`
- [infrastructure/docker/tests/security/untrusted-image.md](../../tests/security/untrusted-image.md) — SHA-256 `2b038beade06a3b7d2dcdd30c9e1a1c44bdd2f14df21560607f06614fbd1e937`

# Does not own

This file does not own the actual mechanisms, provider state, protected credentials, actual authorization, operation execution, permission issuance, legal determinations or another component's domain semantics. The named owners report independent results. No active settings or source code are changed here.

# Invariants

Signature evidence for image D1, platform A or prior trust edition cannot qualify D2, platform B or a changed trust profile. Do not equate signature with comprehensive security or financial correctness. Preserve the original subject, scope, version and observation identity; separate proposal, approved policy (where applicable), reported result and independently qualified result. A missing observation cannot become success by omission or retry.

# Integration

```text
authoritative owner descriptor and independently scoped observation
    ↓
IMAGE SIGNING documentary projection
    ↓
qualified review record or explicit unknown/mismatch disposition
```

Logical input: Artifact digest, platform, release identity, trust-policy revision, independently supplied signature verification result and provenance/other conformance references. Output: exact subject/scope, compared revisions and per-reference completeness/result disposition, preserving source ownership and historical observations. The emitted record cannot authorize an operation.

# Scalability

No semantic limit is imposed on legitimate in-scope review records. Use explicit bounded review budgets and stable page continuation, with semantically meaningful unknown or partial results. Partial coverage does not qualify the entire profile.

# Determinism

Pin source identity, exact subject scope, policy/contract edition, approved comparison profile and externally supplied observation cut. Compare by stable scoped identity and preserve distinct historical results. A changed input or rule edition requires requalification.

# Resource safety

Use Safe Rust where eventual implementation is applicable, scoped metadata only and synthetic test fixtures. Preserve private data at its authoritative boundary; do not copy usable credentials, access tokens or private evidence. Release bounded review resources on cancellation, and do not mutate a provider, repository, runtime or external state.

# Errors

Absent or unverifiable trust result, digest mismatch, or unknown trust policy remains unqualified; no actual signing or private key access. Never collapse unsupported, missing, mismatched, incomplete, failed or observed Pass into one label. Retain affected reference identities without exposing private material.

# Serialization

Use versioned typed owner/subject references and input edition, observation/result reference and explicit qualification state. Preserve missing versus unknown versus explicit negative result, with provenance and exact scope. Never serialize raw secrets or actual protected operation payloads.

# Testing

**Proposed; NotRun.** INFRA146-15: Synthetic signature result Pass references artifact D1 while candidate image D2 differs; refuse signature qualification for D2, preserving D1 historical evidence. Check that repeated comparison of the same complete synthetic input preserves original identity and disposition; no active settings, actual provider action or security mechanism is executed. Runtime/operational qualification remains separate.
