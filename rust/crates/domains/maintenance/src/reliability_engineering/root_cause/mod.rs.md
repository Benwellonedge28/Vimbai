<!-- Src Reliability Engineering Root Cause interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `evidence.rs`, `investigation.rs`. The pinned owner design declares `src/reliability_engineering/root_cause/mod.rs` at line 2087.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose only agreed DTOs/read or submit ports from this namespace; keep backend selection and authority checks behind the boundary. Preserve sibling distinctions across `causal_relationship.rs`, `contributing_factor.rs`, `corrective_action.rs`, `effectiveness_review.rs`, `evidence.rs`, `investigation.rs`. A module import must not dispatch work or read stores. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence. Verify the declared composition of these previously qualified child contracts: `evidence.rs`, `investigation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
reviewed civilian asset evidence and responsible analyst
   ↓
Src Reliability Engineering Root Cause interface composition
   ↓
maintenance engineering record reader
~~~

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by analysis revision and stable related-object IDs rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Fail startup/registration on incompatible declared capability; optional absent provider is explicit Unsupported. A retry must not instantiate another owner or replay business effects.

# Serialization

Use a versioned representation carrying configuration, analysis type and revision, scoped evidence IDs and review state. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

**Proposed; NotRun.** Effectiveness after closure. Given two competing causal explanations and a closed action reference with no effectiveness observations, keep causality status and effectiveness unresolved. Attach a later qualified review to one configuration edition only; replay of a different edition must not reuse that conclusion. For this module, compare closure over `evidence.rs`, `investigation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
