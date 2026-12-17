# Batch 083 existing design reconciliation

Prior content and past clarifications retained in full. These notes specify safe boundaries for the first implementation handoff, not code or confirmed runtime support.

| Master candidate | Area | Clarification |
|---|---|---|
| [rust/crates/domains/accounting/ACCOUNTING-DESIGN.md](../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) | Independent job cost and accounting handoff | Accounting treatment and durable ledger proof do not follow from maintenance completion or rollup. |
| [rust/crates/domains/assets/ASSETS-DESIGN.md](../rust/crates/domains/assets/ASSETS-DESIGN.md) | Completion and readiness | Salvage or depreciation state cannot determine physical availability or retirement. |
| [rust/crates/domains/audit/AUDIT-DESIGN.md](../rust/crates/domains/audit/AUDIT-DESIGN.md) | Read cuts and legacy preservation | Preserve original meter epochs and work identities through migration and correction. |
| [rust/crates/domains/automation/AUTOMATION-DESIGN.md](../rust/crates/domains/automation/AUTOMATION-DESIGN.md) | Unique work order | Scheduler intent has no automatic equipment, asset, inventory or accounting effects. |
| [rust/crates/domains/costing/COSTING-DESIGN.md](../rust/crates/domains/costing/COSTING-DESIGN.md) | Independent job cost and accounting handoff | Qualify parts and labor independently; the maintenance order does not become another costing job. |
| [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md](../rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md) | Meter evidence and cycle eligibility | Verified exact usage across meter epochs gates one due cycle; unqualified evidence is Unknown. |
| [rust/crates/domains/maintenance/docs/architecture/authority-boundaries.md](../rust/crates/domains/maintenance/docs/architecture/authority-boundaries.md) | Completion and readiness | Completion, operational release and authoritative asset lifecycle are independently evidenced. |
| [rust/crates/domains/maintenance/docs/planning/work-orders.md](../rust/crates/domains/maintenance/docs/planning/work-orders.md) | Unique work order | Enforce work-order authorization and one candidate per cycle with durable replay. |
| [rust/crates/domains/maintenance/docs/strategies/preventive.md](../rust/crates/domains/maintenance/docs/strategies/preventive.md) | Meter evidence and cycle eligibility | Use pinned inclusive due thresholds and preserve cycle progress across authorized meter resets. |
| [rust/crates/domains/reporting/REPORTING-DESIGN.md](../rust/crates/domains/reporting/REPORTING-DESIGN.md) | Read cuts and legacy preservation | Keep observed reading, work status, cost qualification and accounting outcome separate in a pinned view. |
