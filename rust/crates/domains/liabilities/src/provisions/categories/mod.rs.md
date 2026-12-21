<!-- Src Provisions Categories interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `custom_provision.rs`, `decommissioning.rs`, `environmental.rs`, `litigation.rs`, `onerous_contracts.rs`, `remediation.rs`, `restructuring.rs`, `warranties.rs`. The pinned owner design declares `src/provisions/categories/mod.rs` at line 482.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`custom_provision`, `decommissioning`, `environmental`, `litigation`, `onerous_contracts`, `remediation`, `restructuring`, `warranties`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `custom_provision.rs`, `decommissioning.rs`, `environmental.rs`, `litigation.rs`, `onerous_contracts.rs`, `remediation.rs`, `restructuring.rs`, `warranties.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Legal, compliance and Accounting references
   ↓
Src Provisions Categories interface composition
   ↓
Liability provision classification
~~~

# Scalability

No semantic limit is imposed on valid provisions/categories records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by approved assessment vintage, qualifying event and stable scenario ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Use owner-approved calculations over scoped data; do not store unnecessary case evidence or treat cancelled work as no obligation.

# Errors

Use typed outcomes for EvidenceMissing / InvalidLikelihood / Indeterminate / UnapprovedMeasurement. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `category_ref`, `obligation_ref`, `source_rev`, `basis`, `scope`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Provision evidence compatibility (NotRun). For USD80 best estimate with omitted or invalid probable flag, reproduce legacy Calculations response unchanged; its default true may label the row recognized. A qualified new assessment without explicit probability evidence returns EvidenceMissing and cannot request posting. Explicit false and explicit qualified true are distinguishable, with the recognition decision still owned by Accounting. For this module, compare closure over `custom_provision.rs`, `decommissioning.rs`, `environmental.rs`, `litigation.rs`, `onerous_contracts.rs`, `remediation.rs`, `restructuring.rs`, `warranties.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
