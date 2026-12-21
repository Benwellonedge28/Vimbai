<!-- Src Provisions interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `best_estimate.rs`, `discount_unwinding.rs`, `discounting_reference.rs`, `estimate_revision.rs`, `expected_value_reference.rs`, `probability_reference.rs`, `provision_movements.rs`, `provision_record.rs`, `recognition_assessment.rs`, `reimbursement_reference.rs`, `reversal.rs`, `utilization.rs`. The pinned owner design declares `src/provisions/mod.rs` at line 467.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`best_estimate`, `discount_unwinding`, `discounting_reference`, `estimate_revision`, `expected_value_reference`, `probability_reference`, `provision_movements`, `provision_record`, `recognition_assessment`, `reimbursement_reference`, `reversal`, `utilization`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `best_estimate.rs`, `discount_unwinding.rs`, `discounting_reference.rs`, `estimate_revision.rs`, `expected_value_reference.rs`, `probability_reference.rs`, `provision_movements.rs`, `provision_record.rs`, `recognition_assessment.rs`, `reimbursement_reference.rs`, `reversal.rs`, `utilization.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified event, evidence and measurement owners
   ↓
Src Provisions interface composition
   ↓
Liability provision assessment
~~~

# Scalability

No semantic limit is imposed on valid provisions records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by approved assessment vintage, qualifying event and stable scenario ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Use owner-approved calculations over scoped data; do not store unnecessary case evidence or treat cancelled work as no obligation.

# Errors

Use typed outcomes for EvidenceMissing / InvalidLikelihood / Indeterminate / UnapprovedMeasurement. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `provision_ref`, `probability_evidence`, `basis`, `as_of`, `cost`, `currency`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Provision evidence compatibility (NotRun). For USD80 best estimate with omitted or invalid probable flag, reproduce legacy Calculations response unchanged; its default true may label the row recognized. A qualified new assessment without explicit probability evidence returns EvidenceMissing and cannot request posting. Explicit false and explicit qualified true are distinguishable, with the recognition decision still owned by Accounting. For this module, compare closure over `best_estimate.rs`, `discount_unwinding.rs`, `discounting_reference.rs`, `estimate_revision.rs`, `expected_value_reference.rs`, `probability_reference.rs`, `provision_movements.rs`, `provision_record.rs`, `recognition_assessment.rs`, `reimbursement_reference.rs`, `reversal.rs`, `utilization.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
