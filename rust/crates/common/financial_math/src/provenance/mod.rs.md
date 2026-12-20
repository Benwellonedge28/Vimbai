<!-- Src Provenance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `calculation_lineage.rs`, `calculation_provenance.rs`, `convergence_evidence.rs`, `input_provenance.rs`, `method_provenance.rs`, `precision_evidence.rs`, `reproducibility_manifest.rs`, `rounding_evidence.rs`. The pinned owner design declares `src/provenance/mod.rs` at line 901.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `calculation_lineage`, `calculation_provenance`, `convergence_evidence`, `input_provenance`, `method_provenance`, `precision_evidence`, `reproducibility_manifest`, `rounding_evidence`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `calculation_lineage.rs`, `calculation_provenance.rs`, `convergence_evidence.rs`, `input_provenance.rs`, `method_provenance.rs`, `precision_evidence.rs`, `reproducibility_manifest.rs`, `rounding_evidence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Exact requester facts and mathematical witness
   ↓
Src Provenance interface composition
   ↓
Calculation reproducibility
~~~

# Scalability

No semantic limit is imposed on valid provenance records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved financial equation version, domain, candidate order and original input sequence. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use established bounded numeric methods for financial calculations only; distinguish failure/budget/cancellation from no root.

# Errors

Use typed MultipleCandidates / ResidualUnsupported / NoQualifiedResult / BudgetExhausted outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `request_ref`, `input_ref`, `method_rev`, `policy_rev`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Root ambiguity, bounds and reproducibility (NotRun). For the financial periodic cashflow series -USD100, +USD230, -USD132, both 10% and 20% are valid IRR candidates on a declared [0%,30%] financial rate domain. Return both or explicit ambiguity under approved precision, not silently the first. Re-evaluate original residual for every qualified candidate. Force an insufficient execution budget and report incomplete/exhausted, not no root. Replay version-pinned requests with the same method/policy. For this module, compare closure over `calculation_lineage.rs`, `calculation_provenance.rs`, `convergence_evidence.rs`, `input_provenance.rs`, `method_provenance.rs`, `precision_evidence.rs`, `reproducibility_manifest.rs`, `rounding_evidence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
