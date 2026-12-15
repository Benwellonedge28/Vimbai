# Ledger authority reconciliation — batch 012

Pinned repository: Benwellonedge28/Vimbai, commit `2d52888d0b9532e0b9586e251aad44dc9bfca575`.
Evidence: kernel/ledger-core/LEDGER-DESIGN.md blob `4bea505c8c096a97584d41667e71b28d9d6495eb`; kernel/ledger-services/LEDGER-SERVICES-DESIGN.md blob `aedc049b862c1bb94be60f914745af76fd8035de`. First 4500 characters of each inspected; services section 0 controls ambiguous earlier text. No implementation certification.

| Capability | Authority | Accounting obligation |
|---|---|---|
| Recognition and correction decisions | Accounting | Produce policy-versioned intent, not direct storage mutation |
| Account resolution | Ledger Services | Supply semantic requirements and reject ambiguity |
| Exact posting and reversal invariants | Ledger Core | Submit intent through established execution path; never duplicate validation |
| Atomic commit, CAS, durability | Database adapter | Require verified receipt before asserting posted state |
| Matching and reconciliation operations | Ledger Services | Consume discrepancies and decide accounting corrections |
| Canonical proofs | Ledger Core | Consume verification evidence, not independent hash chain |
| Snapshot and query orchestration | Ledger Services | Bind statements to explicit scope, watermark and completeness |

## Acceptance gates
- Validation success without durable receipt never yields posted status.
- Unknown commit outcome remains unknown; lookup and retry preserve operation identity; conflicting reuse fails.
- Effective and recording time remain distinct; reports do not require artificial period closure.
- Document approval binds revision; document status cannot rewrite financial history.
- Reconciliation tolerance cannot relax Core invariants; accounting corrections return through the normal posting path.
- No consumer-specific branches, reverse dependency, duplicate posting engine or direct accounting database mutation for ledger effects.
- Existing ledger_book and subsidiary_journals capabilities must be preserved via verified migration; no deletion authorized.
