# Economic Fact Contract

## Normative design
Require stable fact identity, schema version, source provenance, effective and recorded time, scope, typed quantities, evidence references and correction lineage. Resolve common types and existing contracts first. Validate units, currency, scope and schema compatibility. Unknown mandatory semantics fail explicitly; optional extensions may be retained without interpretation.

## Verification
Map to existing contracts before adding interfaces. Require positive, negative, replay and dependency-boundary tests appropriate to this requirement. Record unresolved gaps in the ownership register.

Status: design proposal; implementation and repository verification pending.


## Batch 009 controlling clarification
Common Economic Events owns universal event representation; Accounting owns accounting interpretation only. Common Valuation owns generic economic measurement capabilities; Accounting selects the accounting basis. Calculations candidates require admission evidence. No upstream Rust implementation used. See reconciliation/SPECIALIST-COMMON-AUTHORITY.md, CALCULATIONS-ADMISSION-RECONCILIATION.md and ACCOUNTING-EVENT-BOUNDARY.md under accounting/docs/.

## As built, 2027-01-02

Built in `src/universal/fact_contract.rs`, with its tests.
