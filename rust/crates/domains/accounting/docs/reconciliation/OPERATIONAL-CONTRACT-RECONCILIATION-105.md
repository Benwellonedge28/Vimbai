# Operational contract reconciliation 105

Design-only review of six existing archive documents; no upstream implementation inspection. Proposed paths are not verified APIs.

## CONTINUOUS-ACCOUNTING

Allocation: `temporal/continuous.rs`.

Pin one authoritative revision per report; pending schedule adjustments are separately labelled, never committed balances. Runtime schedules work; Accounting determines due treatment. If projection lags, use authoritative snapshot or disclose older revision and completeness.

## TEMPORAL-ACCOUNTING

Allocation: `temporal/as_of.rs; temporal/historical_replay.rs`.

Record economic effective time, recognition time, authoritative recording time and knowledge cutoff separately. Preserve original policy and evidence versions; corrections create new lineage. Delegate calendar validation to Common.

## FINANCIAL-STATEMENTS

Allocation: `statements/definitions.rs; statements/reconciliation.rs`.

Bind reporting perimeter, currency purpose, policy revision, ledger snapshot and completeness to each statement. Distinguish stock at instant from flow over interval. Ledger Services supplies evidence; Accounting classifies and interprets discrepancies.

## ACCOUNTING-FINALITY

Allocation: `execution/outcome_resolution.rs; execution/provisional.rs`.

Track decision approval, ledger commitment and report certification independently. Unknown commit remains unknown; lookup original operation identity before retry. A verified durable receipt binds scope, intent and authoritative revision.

## ACCOUNTING-INTEROPERABILITY

Allocation: `api/commands.rs; api/queries.rs; api/capabilities.rs`.

Negotiate schema and required capabilities independent of caller identity. Reject unsupported mandatory fields and preserve compatible optional semantics. Transport, bindings and replication remain outside Accounting.

## ACCOUNTING-GOVERNANCE

Allocation: `policy/judgments.rs; policy/versions.rs`.

Bind approval evidence to exact decision digest, scope, policy revision and required segregation constraints. Security and Workflow enforce authority; Accounting defines business requirements. Changed intent requires reevaluation and approval.
