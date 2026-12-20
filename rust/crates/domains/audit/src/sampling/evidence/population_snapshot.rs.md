<!-- Qualify population snapshot in audit sampling / evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns population snapshot evidence, qualification and historical references in sampling / evidence.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Record completeness, selection eligibility, explicitly approved statistical or nonstatistical method, and seed where used. Delegate mathematics to Statistics and preserve uncertainty. Missing amounts are not zero; a targeted sample cannot claim a statistical bound. Freeze a qualified source cutoff and ordered IDs, reporting omitted or ineligible items distinctly. Keep this sampling / evidence outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified sampling / evidence input for population snapshot
   ↓
Qualify population snapshot in audit sampling / evidence
   ↓
Authorized audit sampling / evidence reviewer
~~~

# Scalability

Page population snapshot by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact population snapshot evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior population snapshot unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `PopulationId`, `Snapshot`, `MethodEdition`, `SelectionSeed`, `SelectedIds`, `Currency`, `Confidence`, `EvaluationStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Exercise Rev176 E against the named population snapshot evidence kind: With 10 eligible population rows on one pinned snapshot, selecting 4 under a preapproved design records four distinct IDs, the seed and method. Reordering input preserves selection. A separate targeted sample makes no statistical inference; 0.95 renders 95%, not 9500%.
