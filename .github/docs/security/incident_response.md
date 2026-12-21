# Ownership

**Proposed documentary resolution; actual implementation and acceptance NotRun.** This file owns the incident evidence/status projection correlating observed finding, qualified classification, scoped response approval, owner-supplied outcome and post-incident review. Authority remains with Designated incident owner and repository owner. Exact planned location `.github/docs/security/incident_response.md`; [pinned master](../../GITHUB-DESIGN.md#L2253) line 2253 and contextual lines 1465–1473, 1575–1579.

Proposed decision: Require an identified incident owner, explicit impact classification, scoped authorization for any response and independently verified recovery evidence. Maintain a protected review trail; repository recovery must not automatically restore or alter production financial databases. Concrete response plans and communication channels require separate owner approval. Explicit owner approval is required for the proposed normative policy and any actual provider or operational change.

This is a distinct owner-local document, linking rather than replacing these source contracts:

- [.github/security/incident_response/incident_classification.md](../../security/incident_response/incident_classification.md) — SHA-256 `6e39758077e2c287143c6464efd883899a1ed6b89cc18a66787336e39d456f58`
- [.github/security/incident_response/post_incident_review.md](../../security/incident_response/post_incident_review.md) — SHA-256 `1132f02af8931d28e89b4fec660d6582e007f634fa4b0f81aea4c41c17cab1cf`

# Does not own

This file does not own the actual mechanisms, provider state, protected credentials, actual authorization, operation execution, permission issuance, legal determinations or another component's domain semantics. The named owners report independent results. No active settings or source code are changed here.

# Invariants

An observed alert is not a confirmed incident; a response request is not completed containment or recovery. Never claim restored trust from one status label. Preserve the original subject, scope, version and observation identity; separate proposal, approved policy (where applicable), reported result and independently qualified result. A missing observation cannot become success by omission or retry.

# Integration

```text
authoritative owner descriptor and independently scoped observation
    ↓
incident response documentary projection
    ↓
qualified review record or explicit unknown/mismatch disposition
```

Logical input: Incident reference, affected asset and revision, classification evidence, approved response scope, externally supplied outcome and review references. Output: exact subject/scope, compared revisions and per-reference completeness/result disposition, preserving source ownership and historical observations. The emitted record cannot authorize an operation.

# Scalability

No semantic limit is imposed on legitimate in-scope review records. Use explicit bounded review budgets and stable page continuation, with semantically meaningful unknown or partial results. Partial coverage does not qualify the entire profile.

# Determinism

Pin source identity, exact subject scope, policy/contract edition, approved comparison profile and externally supplied observation cut. Compare by stable scoped identity and preserve distinct historical results. A changed input or rule edition requires requalification.

# Resource safety

Use Safe Rust where eventual implementation is applicable, scoped metadata only and synthetic test fixtures. Preserve private data at its authoritative boundary; do not copy usable credentials, access tokens or private evidence. Release bounded review resources on cancellation, and do not mutate a provider, repository, runtime or external state.

# Errors

If classification, response approval, or recovery evidence is absent, mark the corresponding status Unknown and preserve original incident identity. Never collapse unsupported, missing, mismatched, incomplete, failed or observed Pass into one label. Retain affected reference identities without exposing private material.

# Serialization

Use versioned typed owner/subject references and input edition, observation/result reference and explicit qualification state. Preserve missing versus unknown versus explicit negative result, with provenance and exact scope. Never serialize raw secrets or actual protected operation payloads.

# Testing

**Proposed; NotRun.** INFRA146-06: Synthetic incident I1 has classification evidence and a response request, but no completed response or recovery result. Keep both outcome states Unknown, not recovered. Check that repeated comparison of the same complete synthetic input preserves original identity and disposition; no active settings, actual provider action or security mechanism is executed. Runtime/operational qualification remains separate.
