<!-- Pension migration exact precision verification; planned design only, no implementation claimed. -->

# Ownership

This file owns monetary precision administrative evidence status, stable source links and retained decisions in pensions tests / migration.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Restored records are not writer authority. Preserve exact source identity and original operation across retries and cutover. Isolate the monetary precision fixture, freeze its inputs and assert the owned outcome plus absence of unrelated writes; benchmark evidence is not a semantic pass. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped tests / migration source references
   ↓
Pension migration exact precision verification
   ↓
Authorized pensions tests / migration reviewer
~~~

# Scalability

Page by the stable monetary precision identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use Safe Rust and synthetic scoped fixtures. This design qualifies inert readback only and cannot mutate an authoritative source.

# Errors

When qualification fails, return the fixture-specific discrepancy with unchanged prior evidence and no inferred pass.

# Serialization

Version `source_identity`, `target_identity`, `original_operation_id`, `writer_epoch`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Original Rev176 §P08 is the governing scenario. New module-specific negative case (proposed): An isolated test converts fictional member reference M1 and USD 12.340001 source amount to a staged USD 12.340000 target amount. Counts, member reference and a two-decimal display agree. Exact comparison must reject cutover evidence and certify no writes to the source, even though display values match.
