# Ownership

This file owns composition of the Liability Audit interfaces declared at [pinned Audit design](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L2096): `liability_population.rs`, `liability_completeness.rs`, `obligation_existence.rs`, `contractual_evidence.rs`, `unrecorded_liability_search.rs`, `maturity_assessment.rs`, `provision_assessment.rs`, `contingent_liability_assessment.rs`, `liability_conclusion.rs`.

# Does not own

This file does not own Liability administration, Accounting recognition, asset measurement, settlement or posting, or implementation of its child procedures.

# Invariants

Expose only the declared roles at a frozen scope and evidence edition. Distinguish incomplete coverage, an observed negative result and an authorized final decision. A missing child cannot be filled through the Asset Audit sibling. Constructing or importing the facade has no effects.

# Integration

~~~text
qualified evidence references and Audit engagement scope
   ↓
Liability Audit facade
   ↓
explicitly invoked child procedures and scoped assurance results
~~~

# Scalability

No semantic limit is imposed on eligible evidence. Pass operation budgets, coverage and scoped cursors to procedures and surface incomplete reads.

# Determinism

Freeze engagement, Book, period, criteria edition and input revisions. Ordered same-scope replay produces the same typed result.

# Resource safety

Use Safe Rust, bounded evidence views, cooperative cancellation and scoped opaque references. Import or construction must not contact stores, providers or posting services.

# Errors

Distinguish missing child, missing owner evidence, incompatible scope and incomplete coverage. None qualifies success.

# Serialization

Import has no wire effect. Version request scope, Book, owner cut, source revision and distinct result tag per child. Keep confidential payloads with their qualified owners.

# Testing

**Proposed; NotRun.** Extend [D137-A](../../../liabilities/LIABILITIES-ACCEPTANCE-137.md#d137-a) with isolated synthetic evidence.

Compose exactly nine Liability roles with fake owner ports. Use two Books with the same displayed obligation label; Book B evidence supplied to Book A must give ScopeMismatch. Omit a required child and require incomplete rather than borrowing an Asset role.

Record the frozen Book scope, criteria edition, original owner evidence and observed result. Audit makes no source-owner writes, payments or postings.
