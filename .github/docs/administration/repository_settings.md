# Ownership

**Proposed documentary resolution; actual implementation and acceptance NotRun.** This file owns the administration review record for desired feature and visibility references, actual provider observations, and divergences; policy identity stays with governance. Authority remains with Repository owner and repository hosting provider. Exact planned location `.github/docs/administration/repository_settings.md`; [pinned master](../../GITHUB-DESIGN.md#L2229) line 2229 and contextual lines 643–655, 807–809.

Proposed decision: Preserve the current repository state unless explicit owner approval authorizes a reviewed change. Proposed settings are never treated as active; no visibility, branch or permission defaults are silently imposed. Explicit owner approval is required for the proposed normative policy and any actual provider or operational change.

This is a distinct owner-local document, linking rather than replacing these source contracts:

- [.github/governance/repository/feature_configuration.md](../../governance/repository/feature_configuration.md) — SHA-256 `c96f5139707bb2a9d270116fd6b5e87c1afc99fbad9a84a6d5637ac9bbed5684`
- [.github/governance/repository/settings_reconciliation.md](../../governance/repository/settings_reconciliation.md) — SHA-256 `e04ad264aeb5be63055ed47845bf5324633a44c66e88aafeeea0911606b79760`
- [.github/governance/repository/visibility.md](../../governance/repository/visibility.md) — SHA-256 `50f77f5d5680261164ae8fbb8d85e55b476dd41264c396305c108f9d9dc5155a`

# Does not own

This file does not own the actual mechanisms, provider state, protected credentials, actual authorization, operation execution, permission issuance, legal determinations or another component's domain semantics. The named owners report independent results. No active settings or source code are changed here.

# Invariants

Declared desired state, independently observed active state, and a completed authorized change are three separately identified records. Preserve the original subject, scope, version and observation identity; separate proposal, approved policy (where applicable), reported result and independently qualified result. A missing observation cannot become success by omission or retry.

# Integration

```text
authoritative owner descriptor and independently scoped observation
    ↓
repository settings documentary projection
    ↓
qualified review record or explicit unknown/mismatch disposition
```

Logical input: Repository identity, exact reviewed settings revision, observed provider configuration reference and authorized change receipt reference. Output: exact subject/scope, compared revisions and per-reference completeness/result disposition, preserving source ownership and historical observations. The emitted record cannot authorize an operation.

# Scalability

No semantic limit is imposed on legitimate in-scope review records. Use explicit bounded review budgets and stable page continuation, with semantically meaningful unknown or partial results. Partial coverage does not qualify the entire profile.

# Determinism

Pin source identity, exact subject scope, policy/contract edition, approved comparison profile and externally supplied observation cut. Compare by stable scoped identity and preserve distinct historical results. A changed input or rule edition requires requalification.

# Resource safety

Use Safe Rust where eventual implementation is applicable, scoped metadata only and synthetic test fixtures. Preserve private data at its authoritative boundary; do not copy usable credentials, access tokens or private evidence. Release bounded review resources on cancellation, and do not mutate a provider, repository, runtime or external state.

# Errors

Unknown actual state cannot qualify settings as reconciled. Drift or a superseded approval cannot be treated as successful remediation. Never collapse unsupported, missing, mismatched, incomplete, failed or observed Pass into one label. Retain affected reference identities without exposing private material.

# Serialization

Use versioned typed owner/subject references and input edition, observation/result reference and explicit qualification state. Preserve missing versus unknown versus explicit negative result, with provenance and exact scope. Never serialize raw secrets or actual protected operation payloads.

# Testing

**Proposed; NotRun.** INFRA146-03: A synthetic desired feature descriptor F1 is on, provider observation O1 reports off. Classify Drift; do not report a change or silently adopt F1. Check that repeated comparison of the same complete synthetic input preserves original identity and disposition; no active settings, actual provider action or security mechanism is executed. Runtime/operational qualification remains separate.
