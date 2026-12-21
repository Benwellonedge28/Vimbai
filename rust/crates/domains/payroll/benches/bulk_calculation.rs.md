# Ownership

This file owns the design for benchmark design for bounded batches of synthetic payroll candidates. Planned source `rust/crates/domains/payroll/benches/bulk_calculation.rs`, listed in `rust/crates/domains/payroll/PAYROLL-DESIGN.md` line 3135. This is a proposed test/benchmark design, not test code or execution evidence. Payroll owns remuneration calculation candidates and their domain evidence. Human Resources owns employment, time and leave source records; Taxation, Pensions and Insurance own their respective authority; Accounting recognition and Ledger Services/Ledger Core posting and receipts are independent.

# Does not own

This file does not create independent owner services, authorize protected operations, make external legal determinations, post financial effects, move funds or change existing source. Preserve the designated owner contracts instead of duplicating them.

# Invariants

- Compare 100 and 1000 identical-shape independent fixture records under declared budgets. Required outcome: Record workload sizes, completion and memory; assert same per-record results before comparing time.
- Keep source IDs, Book/organization scope, edition, currency/unit and documented result status distinct; numerical or descriptive agreement alone is insufficient evidence.
- Missing qualified information stays unresolved and is never converted into a zero, actual accepted result or posted financial event.

# Integration

```text
qualified owner input and synthetic record references
    ↓
payroll/benches/bulk_calculation
    ↓
payroll documentary verification or reporting consumer
```

Pass only record references and explicitly typed values. Other authorities provide independent evidence; no test fixture establishes live authorization or settlement.

# Scalability

No semantic limit is imposed on legitimate record sets for benchmark design for bounded batches of synthetic payroll candidates. Process bounded fixture workloads, preserve complete source coverage or record incomplete progress, and apply configurable resource budgets instead of silent truncation.

# Determinism

Pin source record identities, applicable editions and fixture assumptions. Same inputs, including explicit missing states and original revisions, produce the same documentary or exact arithmetic outcome independently of display labels or incidental ordering. Performance observations must report actual workload and environment rather than claim unsupported thresholds.

# Resource safety

Use safe Rust and authoritative exact Common Money and unit representations where monetary or quantity values are involved. Fixture data is synthetic, scoped and free of actual private information. Do not connect to live economic systems. Release bounded work resources on cancellation without converting uncertain state into success.

# Errors

Document missing or contradictory references, unsupported editions, incompatible units and resource exhaustion as distinct unresolved or rejected states. Never infer completed financial, operational or legal effects from an administrative acknowledgement.

# Serialization

Preserve scoped source references, operation identity, effective/recorded revision, result status and declared currency/units and precision where present. Use existing approved wire and Common contracts; do not define a competing serializer or expose confidential source content.

# Testing

Proposed EXT139-8848 (NotRun). Fixture: Compare 100 and 1000 identical-shape independent fixture records under declared budgets. Expected: Record workload sizes, completion and memory; assert same per-record results before comparing time. Verify exact source identities, typed values and statuses rather than only totals or counts. This fixture has not been executed.
