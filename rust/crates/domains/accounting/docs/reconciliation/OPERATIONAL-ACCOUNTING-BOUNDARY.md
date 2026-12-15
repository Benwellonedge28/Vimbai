# Operational Accounting Boundary

Batch 014. Pinned repository commit `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Evidence: characters 1–2200 of each design, not full contract review. Proposed accounting-side reconciliation only.

## Inventory

Source: `rust/crates/domains/inventory/INVENTORY-DESIGN.md`, blob `92bbb37a6c8bec3d6773a02e1975981434822bce`.

- Domain evidence: Stock movement, quantity, ownership and count evidence.
- Accounting boundary: Recognise inventory, write-downs and cost of sales; never maintain a competing stock register.
- Acceptance vector: Receipt, transfer and sale conserve quantities; transfer does not automatically imply revenue.
- Status: preliminary; verify complete contracts, compatibility and authoritative API availability before migration.

## Costing

Source: `rust/crates/domains/costing/COSTING-DESIGN.md`, blob `5cce306c77eb02b1f9d129eeb00eb083f78c0b9d`.

- Domain evidence: Cost objects, allocation results and allocation basis.
- Accounting boundary: Select capitalisable versus expensed costs; consume cost results without reallocation.
- Acceptance vector: Allocated totals reconcile to source costs; abnormal waste is separately assessed.
- Status: preliminary; verify complete contracts, compatibility and authoritative API availability before migration.

## Manufacturing

Source: `rust/crates/domains/manufacturing/MANUFACTURING-DESIGN.md`, blob `55b54e11898dc4fe9de2bc1bf1caa86ee7ddf6c2`.

- Domain evidence: Production completion, consumption, scrap and yield evidence.
- Accounting boundary: Recognise WIP, finished goods and production variances.
- Acceptance vector: Partial completion and scrap preserve cost lineage; no duplicate inventory movement.
- Status: preliminary; verify complete contracts, compatibility and authoritative API availability before migration.

## Projects

Source: `rust/crates/domains/projects/PROJECTS-DESIGN.md`, blob `124bac087f352b55e0ef970a98bd515609122ac0`.

- Domain evidence: Project identifiers, progress, milestones and approved execution evidence.
- Accounting boundary: Recognise project revenue, expenditure, contract positions and impairment.
- Acceptance vector: Progress alone does not establish revenue; policy and contract evidence required.
- Status: preliminary; verify complete contracts, compatibility and authoritative API availability before migration.

## Shared contract
Use canonical Common economic events and references, explicit evidence revisions, policy versions, book scope and effective dates. Return typed missing-evidence or unsupported-treatment outcomes. No consumer-name dispatch. Use existing ledger execution path and durable receipt; no independent balance authority. Preserve existing interfaces until parity and migration are verified. No upstream Rust inspection or modification in this batch.
