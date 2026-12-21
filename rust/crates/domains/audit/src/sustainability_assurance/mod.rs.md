<!-- Src Sustainability Assurance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assurance_level.rs`, `climate_risk_reference.rs`, `emission_disclosure_assessment.rs`, `sustainability_conclusion.rs`, `sustainability_control_assessment.rs`, `sustainability_criteria.rs`, `sustainability_disclosure_reference.rs`, `sustainability_engagement.rs`, `sustainability_estimate_assessment.rs`, `sustainability_materiality.rs`, `value_chain_evidence.rs`. The pinned owner design declares `src/sustainability_assurance/mod.rs` at line 2277.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preserve disclosed assumptions, uncertainty, period, measurement boundary and assurance scope. Verify independently qualified evidence without copying calculation engines or deciding legal duties. Expose only the mapped child interfaces from this root: `assurance_level.rs`, `climate_risk_reference.rs`, `emission_disclosure_assessment.rs`, `sustainability_conclusion.rs`, `sustainability_control_assessment.rs`, `sustainability_criteria.rs`, `sustainability_disclosure_reference.rs`, `sustainability_engagement.rs`, `sustainability_estimate_assessment.rs`, `sustainability_materiality.rs`, `value_chain_evidence.rs`. Importing them does not create an engagement or grant authority. Verify the declared composition of these previously qualified child contracts: `assurance_level.rs`, `climate_risk_reference.rs`, `emission_disclosure_assessment.rs`, `sustainability_conclusion.rs`, `sustainability_control_assessment.rs`, `sustainability_criteria.rs`, `sustainability_disclosure_reference.rs`, `sustainability_engagement.rs`, `sustainability_estimate_assessment.rs`, `sustainability_materiality.rs`, `value_chain_evidence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
sector references and qualified model/methodology owners
   ↓
Src Sustainability Assurance interface composition
   ↓
specialist assurance review
~~~

# Scalability

No semantic limit is imposed on eligible sustainability assurance module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `BoundaryMismatch`, `MethodUnavailable`, `CoverageIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `MandateId`, `SectorProfile`, `SourceSnapshot`, `MethodEdition`, `MeasurementUnit`, `UncertaintyRef`, `Assessment`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. A measured zero and a missing environmental reading remain distinct; a model estimate must be labelled as such and does not fill the evidence gap unless an approved method expressly authorizes that qualified treatment. For this module, compare closure over `assurance_level.rs`, `climate_risk_reference.rs`, `emission_disclosure_assessment.rs`, `sustainability_conclusion.rs`, `sustainability_control_assessment.rs`, `sustainability_criteria.rs`, `sustainability_disclosure_reference.rs`, `sustainability_engagement.rs`, `sustainability_estimate_assessment.rs`, `sustainability_materiality.rs`, `value_chain_evidence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
