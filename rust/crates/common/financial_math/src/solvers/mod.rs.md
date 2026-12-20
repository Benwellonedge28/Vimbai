<!-- Src Solvers interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `convergence_policy.rs`, `financial_equation.rs`, `initial_estimate.rs`, `multiple_roots.rs`, `no_root.rs`, `residual_validation.rs`, `root_bracket.rs`, `root_isolation.rs`, `root_selection.rs`, `search_domain.rs`, `solver_policy.rs`, `solver_request.rs`, `solver_result.rs`, `solver_validation.rs`. The pinned owner design declares `src/solvers/mod.rs` at line 820.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `convergence_policy`, `financial_equation`, `initial_estimate`, `multiple_roots`, `no_root`, `numerical_backend`, `residual_validation`, `root_bracket`, `root_isolation`, `root_selection`, `search_domain`, `solver_diagnostics`, `solver_policy`, `solver_request`, `solver_result`, `solver_validation`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `convergence_policy.rs`, `financial_equation.rs`, `initial_estimate.rs`, `multiple_roots.rs`, `no_root.rs`, `residual_validation.rs`, `root_bracket.rs`, `root_isolation.rs`, `root_selection.rs`, `search_domain.rs`, `solver_policy.rs`, `solver_request.rs`, `solver_result.rs`, `solver_validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified financial equations and allowed domains
   ↓
Src Solvers interface composition
   ↓
Deterministic financial solver results
~~~

# Scalability

No semantic limit is imposed on valid solvers records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved financial equation version, domain, candidate order and original input sequence. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use established bounded numeric methods for financial calculations only; distinguish failure/budget/cancellation from no root.

# Errors

Use typed MultipleCandidates / ResidualUnsupported / NoQualifiedResult / BudgetExhausted outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `equation_id`, `domain`, `tolerance`, `budget`, `result`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Root ambiguity, bounds and reproducibility (NotRun). For the financial periodic cashflow series -USD100, +USD230, -USD132, both 10% and 20% are valid IRR candidates on a declared [0%,30%] financial rate domain. Return both or explicit ambiguity under approved precision, not silently the first. Re-evaluate original residual for every qualified candidate. Force an insufficient execution budget and report incomplete/exhausted, not no root. Replay version-pinned requests with the same method/policy. For this module, compare closure over `convergence_policy.rs`, `financial_equation.rs`, `initial_estimate.rs`, `multiple_roots.rs`, `no_root.rs`, `residual_validation.rs`, `root_bracket.rs`, `root_isolation.rs`, `root_selection.rs`, `search_domain.rs`, `solver_policy.rs`, `solver_request.rs`, `solver_result.rs`, `solver_validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
