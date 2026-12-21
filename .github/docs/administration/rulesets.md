# Ownership

**Proposed documentary resolution; actual implementation and acceptance NotRun.** This file owns the review-only ruleset administration projection distinguishing the exact desired branch/tag/path protection descriptor from observed active provider rules. Authority remains with Repository owner and hosting-provider protection system. Exact planned location `.github/docs/administration/rulesets.md`; [pinned master](../../GITHUB-DESIGN.md#L2231) line 2231 and contextual lines 782–809, 811–815.

Proposed decision: Keep branch/tag protection and required checks governed by reviewed owner policy. Compare proposed rulesets to provider state; never treat local ruleset JSON as installed. Changes or emergency overrides remain explicit separately approved operations. Explicit owner approval is required for the proposed normative policy and any actual provider or operational change.

This is a distinct owner-local document, linking rather than replacing these source contracts:

- [.github/rulesets/RULESETS-CONTRACT.md](../../rulesets/RULESETS-CONTRACT.md) — SHA-256 `626e5b108dd7b45578c15c1da0382c1776d4c9a069687997263100f4daaf9325`
- [.github/rulesets/verification/reconciliation.md](../../rulesets/verification/reconciliation.md) — SHA-256 `dba379ff24b8f3dc3ab37b50d40b188fe66f13cc32b98b152dd336de5c097c06`
- [.github/rulesets/verification/drift_detection.md](../../rulesets/verification/drift_detection.md) — SHA-256 `98e47fe1202e7a8129c50459f77bb012793eb4ce5279e921a6536fbee95c32c0`

# Does not own

This file does not own the actual mechanisms, provider state, protected credentials, actual authorization, operation execution, permission issuance, legal determinations or another component's domain semantics. The named owners report independent results. No active settings or source code are changed here.

# Invariants

A desired descriptor is not active protection. An observation of a different target or obsolete edition cannot qualify the desired ruleset. Preserve the original subject, scope, version and observation identity; separate proposal, approved policy (where applicable), reported result and independently qualified result. A missing observation cannot become success by omission or retry.

# Integration

```text
authoritative owner descriptor and independently scoped observation
    ↓
rulesets documentary projection
    ↓
qualified review record or explicit unknown/mismatch disposition
```

Logical input: Ruleset ID, target branch/tag/path scope, desired revision, actual observation identity, exception/approval evidence reference. Output: exact subject/scope, compared revisions and per-reference completeness/result disposition, preserving source ownership and historical observations. The emitted record cannot authorize an operation.

# Scalability

No semantic limit is imposed on legitimate in-scope review records. Use explicit bounded review budgets and stable page continuation, with semantically meaningful unknown or partial results. Partial coverage does not qualify the entire profile.

# Determinism

Pin source identity, exact subject scope, policy/contract edition, approved comparison profile and externally supplied observation cut. Compare by stable scoped identity and preserve distinct historical results. A changed input or rule edition requires requalification.

# Resource safety

Use Safe Rust where eventual implementation is applicable, scoped metadata only and synthetic test fixtures. Preserve private data at its authoritative boundary; do not copy usable credentials, access tokens or private evidence. Release bounded review resources on cancellation, and do not mutate a provider, repository, runtime or external state.

# Errors

Missing provider evidence yields Unknown, mismatched target yields ScopeMismatch, and comparison drift remains unresolved. Never collapse unsupported, missing, mismatched, incomplete, failed or observed Pass into one label. Retain affected reference identities without exposing private material.

# Serialization

Use versioned typed owner/subject references and input edition, observation/result reference and explicit qualification state. Preserve missing versus unknown versus explicit negative result, with provenance and exact scope. Never serialize raw secrets or actual protected operation payloads.

# Testing

**Proposed; NotRun.** INFRA146-04: Synthetic desired ruleset R2 protects branch X; observed R2 targets branch Y. Report ScopeMismatch; no new rule or branch permission is implied. Check that repeated comparison of the same complete synthetic input preserves original identity and disposition; no active settings, actual provider action or security mechanism is executed. Runtime/operational qualification remains separate.
