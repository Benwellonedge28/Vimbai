# INV-RETURN-PROPOSE

**Workstream:** Commerce. **Status:** Proposed / NotRun.

Design baselines: [INVENTORY-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md); [CATALOGUE-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/catalogue/CATALOGUE-DESIGN.md); [COSTING-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/COSTING-DESIGN.md). Links identify design context, not evidence of a current implementation.

## Request

Original movement ID, exact quantity, reason and source cut

## Result and authority

Inventory returns bounded inverse movement candidate; finance owns any refund

## Refusal, recovery or atomicity

Cannot exceed eligible unreturned quantity; original remains intact.

## Binding rules

A field is required unless the request explicitly calls it optional. The owning component defines the final native type and boundary codec; a label does not introduce a competing shared type. Use qualified scope and identity references, exact Common Money/Quantity, and pinned versions. An absent prerequisite is a blocked integration, not permission to fabricate a fact. Budget by the active profile; no silent weaker fallback.

For effecting operations, obtain owner evidence for terminal outcomes; a draft, adapter acknowledgement, simulation, or queued item is not commitment. Bind the operation identity to scope and canonical intent wherever retries are supported: equal confirmed retry returns the original outcome, changed intent conflicts, unknown uses owner lookup, and expired evidence is not guessed. No new writer, custody, payment initiation, publication rights, or external sharing is authorized by this text.

## Implementation gate

Map these logical shapes to the existing provider and named types at the pinned revision; preserve existing externally supported behaviors and version access/error semantics. If unavailable, record the missing provider contract and keep the feature disabled. Add a focused conformance test for the stated refusal or uncertainty and inspect independent owner state. Status: NotRun. Safe Rust only; no runtime or production readiness implied.
