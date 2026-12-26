# Obligation Lifecycle Contract

Batch 47 — proposed supplemental design; not implementation evidence.

Repository opening inspected at a8b5ac33941a5a008718c45c6771f0d78de503d3; blob 295e61934bf3f6b7f895f89fda4acac56a06d970. Full source design comparison pending. Governing specification: TERM-SEMANTICS.md. Existing OVL/CO/DA/FC registers remain controlling.

Inputs: scoped contract identity, immutable revision, party roles, typed terms, effective and recorded timestamps, evidence references and evaluation budget. Outputs: obligation candidates with stable term references, condition result and schedule provenance; never a posting or legal enforceability verdict.

A revision supersedes a named predecessor without mutating it. Concurrent incompatible amendments remain conflicting until an external authorised resolution is supplied. Evaluation selects a revision by explicit effective and knowledge cutoffs. Conditions are satisfied, unsatisfied or unresolved; unresolved cannot authorise performance. Partial performance references observed events and retains residual quantity with compatible units; overperformance is a discrepancy, not a silently negative balance. Termination does not erase accrued rights. Settlement authority is external.

Candidate file responsibilities (not new FC identifiers): revision selection in existing contract revision owner; condition evaluation in existing term owner; schedule calculation delegates Calendar; residual arithmetic delegates Common numerical primitives. Do not add parallel stores or workflow engines.

Acceptance: backdated amendment replay; concurrent amendment conflict; unknown trigger; partial performance 30 of 100 leaves 70; incompatible units reject; termination retains prior accrual evidence; budget exhaustion returns incomplete evaluation without fabricated results.
