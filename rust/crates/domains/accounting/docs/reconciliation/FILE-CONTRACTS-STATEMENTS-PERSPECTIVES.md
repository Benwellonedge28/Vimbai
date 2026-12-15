# File Contracts Statements Perspectives

Proposed logical contracts, not implemented Rust or verified upstream signatures. Use canonical Common types, admitted Calculations only, and existing ledger authorities. No consumer-specific dispatch.

## src/statements/

`mod.rs` exposes the approved group interface only; no business logic.

### definitions.rs
- Input: Versioned statement definition, framework and scope.
- Output: Validated semantic line definitions.
- Boundary: Reject ambiguous mappings and cyclic subtotals; no rendering.
- Acceptance: Same definition and snapshot reproduce identical lines.
- Failure: typed reason with evidence reference; no fabricated result or implicit commit.

### classification.rs
- Input: Recognised positions, chart mapping and policy version.
- Output: Statement line assignments with evidence.
- Boundary: No inferred account-name classification; no independent balances.
- Acceptance: Unmapped accounts disclosed or block completeness.
- Failure: typed reason with evidence reference; no fabricated result or implicit commit.

### disclosures.rs
- Input: Recognised positions, judgments and required disclosures.
- Output: Structured disclosure facts and provenance.
- Boundary: Regulatory requirements supplied externally; no invented evidence.
- Acceptance: Missing mandatory evidence marked incomplete.
- Failure: typed reason with evidence reference; no fabricated result or implicit commit.

### comparatives.rs
- Input: Two consistent snapshots and policy transition evidence.
- Output: Comparable lines and restatement explanation.
- Boundary: Never overwrite historical committed results.
- Acceptance: Changed policy and scope explicitly reconciled.
- Failure: typed reason with evidence reference; no fabricated result or implicit commit.

### reconciliation.rs
- Input: Statement totals and authoritative ledger snapshot.
- Output: Discrepancy evidence and completeness status.
- Boundary: Delegate ledger matching and proof verification; no balancing plugs.
- Acceptance: Missing partition cannot yield complete statement.
- Failure: typed reason with evidence reference; no fabricated result or implicit commit.

## src/perspectives/

`mod.rs` exposes the approved group interface only; no business logic.

### dimensions.rs
- Input: Canonical dimension references and applicability policy.
- Output: Validated accounting scope and allocations.
- Boundary: No duplicate dimension registry; allocation math delegated.
- Acceptance: Unknown authorised dimension accepted through declared contract.
- Failure: typed reason with evidence reference; no fabricated result or implicit commit.

### project.rs
- Input: Progress evidence, contract terms and allocated costs.
- Output: WIP and revenue treatment intentions.
- Boundary: No project schedule or cost engine.
- Acceptance: Milestone alone does not force recognition.
- Failure: typed reason with evidence reference; no fabricated result or implicit commit.

### product.rs
- Input: Inventory events, product references and cost evidence.
- Output: Inventory, revenue and expense treatments.
- Boundary: No catalogue or inventory register.
- Acceptance: Returns and write-downs preserve original evidence.
- Failure: typed reason with evidence reference; no fabricated result or implicit commit.

### fund.rs
- Input: Restriction evidence, fund reference and recognised facts.
- Output: Restricted resource classification and release treatment.
- Boundary: No donor registry or cash custody.
- Acceptance: Restricted transfer cannot silently become unrestricted.
- Failure: typed reason with evidence reference; no fabricated result or implicit commit.

### contract.rs
- Input: Rights, obligations, performance and policy evidence.
- Output: Recognition or deferral decision.
- Boundary: No contract lifecycle or valuation engine.
- Acceptance: Invoice without performance can remain deferred.
- Failure: typed reason with evidence reference; no fabricated result or implicit commit.

### consolidation.rs
- Input: Group scope, control evidence, positions and ownership proportions.
- Output: Consolidation adjustments and disclosures.
- Boundary: No ownership registry; delegate unique admitted math; separate consolidation scope.
- Acceptance: Eliminations trace both sides; missing entity blocks completeness.
- Failure: typed reason with evidence reference; no fabricated result or implicit commit.
