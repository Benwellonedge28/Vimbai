<!-- Src Historical module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named historical module interfaces, including `calculation_reproduction.rs`, `calculation_revision.rs`, `historical_calculation.rs`, `historical_input_snapshot.rs`, `historical_method.rs`, `historical_precision_policy.rs`. The pinned owner design declares `src/historical/mod.rs` at line 892.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `calculation_reproduction`, `calculation_revision`, `historical_calculation`, `historical_input_snapshot`, `historical_method`, `historical_precision_policy`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Expose each previously verified child interface only in its declared role: `calculation_reproduction.rs`, `calculation_revision.rs`, `historical_calculation.rs`, `historical_input_snapshot.rs`, `historical_method.rs`, `historical_precision_policy.rs`. Importing the group dispatches no work.

# Integration

~~~text
Qualified previous financial calculations
   ↓
Src Historical module boundary
   ↓
As-of reproducible numerical outputs
~~~

# Scalability

No semantic limit is imposed on valid historical records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved financial equation version, domain, candidate order and original input sequence. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use established bounded numeric methods for financial calculations only; distinguish failure/budget/cancellation from no root.

# Errors

Use typed MultipleCandidates / ResidualUnsupported / NoQualifiedResult / BudgetExhausted outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `calculation_ref`, `input_ref`, `method_rev`, `precision_rev`, `edition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Root ambiguity, bounds and reproducibility (NotRun). For the financial periodic cashflow series -USD100, +USD230, -USD132, both 10% and 20% are valid IRR candidates on a declared [0%,30%] financial rate domain. Return both or explicit ambiguity under approved precision, not silently the first. Re-evaluate original residual for every qualified candidate. Force an insufficient execution budget and report incomplete/exhausted, not no root. Replay version-pinned requests with the same method/policy. In a synthetic composition fixture, import each previously qualified child (`calculation_reproduction.rs`, `calculation_revision.rs`, `historical_calculation.rs`, `historical_input_snapshot.rs`, `historical_method.rs`, `historical_precision_policy.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
