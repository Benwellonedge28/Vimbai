# Manufacturing job costing and partial outputs

Design-only, synthetic, NotRun. Fixture is an ordinary small notebook-stand job; this design does not provide fabrication instructions or perform work. [Contracts](BATCH-069-OPERATION-INDEX.md) · [Trace](BATCH-069-SOURCE-TRACE.md) · [Reconciliation](BATCH-069-RECONCILIATION.md) · [Acceptance](BATCH-069-ACCEPTANCE-METHOD.md).

## Pinned compatibility

Costing's existing job service opens jobs, records cost entries and updates running exact Money totals through separate record calls. Those calls do not by themselves show atomic job/stock/accounting transitions. Its settlement arithmetic is re-exported from the reusable calculation owner; use those boundaries rather than duplicate another numerical engine. The product/process cost calculator totals exact named components; that is not a manufacturing materials ledger. Existing Assets inventory-valuation facade uses f64 inputs and responds with aggregated valuation, not authoritative job output or qualified cost-layer evidence. Accounting stock-adjustment flows serve physical count discrepancies from caller-provided Money and cannot stand in for normal consumption or quality acceptance. Preserve each legacy route, original shapes and identifiers. The Maintenance design is a scoped work-order/equipment authority, not proof of production progress. No present native manufacturing feature is claimed solely from proposed designs.

## Owner contracts and storage

A WorkOrder binds tenant, Book, site, product, approved BOM revision, routing revision and authorized operator scope. Release creates a manufacturing state, not a reservation, shipment or financial effect. Inventory independently owns reservations, actual issue, return, internal movement and receipt. Quality owns inspection and disposition evidence, with separate observed and admitted actions. Timekeeping authorizes work evidence; qualifying labor cost does not mean payroll calculation, liability or pay. Costing resolves material basis and approved labor/overhead policy at one immutable revision vector. Accounting alone qualifies account mappings and fiscal cut; Ledger Services alone confirms committed posting. Documents and Reporting preserve frozen evidence, not derive new financial effects.

Use separate types for PhysicalQuantity(UnitId), CostEquivalent(BasisRev) and Money(CurrencyId); never add these across roles. Work-order commands carry scoped OpId, canonical digest, immutable source references, owner revisions and phase. Persist versioned work/quality disposition, exact source edges, outcome and owner outbox in one admitted owner transaction. The same source evidence can only consume its eligible capacity once. Use durable compare-and-set for conflict, recheck scope at actual effect, and keep Unknown outcomes bound to the same original operation/read grant. Native Safe Rust and a per-Rust-file Markdown companion are required for future implementation. Separate physical disposition and costing; a scrap classification may be eligible to a policy but is not a disposal action or accounting expense. For rework preserve original rejection and link new evidence with distinct line identities; do not count previously issued units as freshly issued automatically.

## Exact oracle

| Evidence or allocation target | Physical or basis state | USD |
|---|---|---:|
| Qualified material issue | Ten input units × USD2 | 20 |
| Independently approved labor measurement | Approved time and rate | 10 |
| Approved overhead allocation | Named policy and driver | 5 |
| Total candidate | Exact component sum | 35 |
| Accepted finished output | Seven physical accepted units; policy weight 7 | 24.50 |
| Separately classified scrap | Policy weight 2; physical quantity not inferred from weight | 7.00 |
| Remaining work in progress | Policy weight 1; not a finished physical unit | 3.50 |

The example allocation policy uses 10 explicitly qualified cost-equivalent units and exact USD3.50 each. It is not a generic rule for scrap treatment or all manufacturing. If eligible policy, units and evidence do not agree, block rather than divide USD35 only by finished units or infer missing progress. Receiving finished stock still requires an independent inventory result. Job may remain open because WIP is unresolved or retained; accepted output does not signal completed job. Under the distinct synthetic accounting assumption that USD35 is independently posted as WIP and that the scrap account and cut qualify, suggested balanced reclassification is Dr Finished Goods USD24.50, Dr approved Scrap account USD7, Cr WIP USD31.50, retaining USD3.50 WIP. No accounting entry without own approval and Ledger proof. No assertion of wages, sale, revenue or payout. Preserve original cuts; a locked period routes to independently adjudicated corrections, never backdating.

## Implement and release in order

1. Snapshot legacy job-cost and physical valuation DTOs and exact contract behavior. Separate work-order, inventory, quality, costing and Accounting owner interfaces. Use approved BOM/route identities and scopes, no same-label joins.
2. Implement reservations and movements with independently durable Inventory outcomes. Test duplicate work order release, material issue, returns, inspection races, quarantine, work-in-progress and rework with original data preserved.
3. Implement immutable JobCut evidence and exact allocation plan, no global mutable costing authority. Verify USD35 and disjoint 24.50/7/3.50, insufficient proof, cost-only corrections and negative-effect checks. Then bind fiscal and Ledger owners separately.
4. Add offline draft/unconfirmed states, separate UI fields and authorized limited exports. Verify original-id lookup after reply loss and restore actual bytes plus frozen evidence graph without running payroll, stock or Accounting processes.
5. Qualify CI per source, exact fixture, artifact and backend; skipped tests NotRun. Pilot pause blocks new effects while retaining authorized WIP and prior proofs. No migration or runtime changes in this batch.
