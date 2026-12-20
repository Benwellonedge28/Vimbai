<!-- Solver diagnostics scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the solver diagnostics contract in Financial Math `solvers`. The pinned owner design declares `src/solvers/solver_diagnostics.rs` at line 835.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Record convergence, domain rejection, exhausted and residual issues independently. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence.

# Integration

~~~text
Qualified financial equations and allowed domains
   ↓
Solver diagnostics scoped evidence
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

**Proposed; NotRun.** At a declared precision, one fixture converges with residual 0.005 and second exhausts budget at 0.02. Preserve both diagnostics without returning failed last candidate as a qualified solution.
