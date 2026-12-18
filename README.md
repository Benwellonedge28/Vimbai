# Vimbai: Integrated Accounting & Finance Management System

Vimbai is a next-generation, comprehensive financial management system designed to streamline and automate all aspects of accounting and finance operations for businesses of all sizes and complexities. Built with a focus on resilience, flexibility, and intelligent automation, Vimbai empowers users with real-time insights and robust control over their financial data.

## Vision

To be the ultimate, adaptive platform for financial management, providing unparalleled automation, data integrity, and analytical capabilities, regardless of connectivity or accounting specialization.

## Key Features & Highlights

🚀 **Offline-First & Hybrid Automation:**
Vimbai is engineered for resilience. Core data entry, processing, and automation tasks function seamlessly offline, synchronizing intelligently when connectivity is restored. Automation agents work in hybrid mode, optimizing tasks for both local device execution and cloud services.

🎙️ **Multimodal Input Integration:**
Revolutionize data entry with intuitive multimodal inputs. Capture documents via **camera (images & continuous video streams)**, dictate transactions and commands using **voice**, or upload **image files**. Intelligent on-device processing extracts data, which users review in a dedicated "Entry Window" before final posting.

🏗️ **One engine behind one gateway:**
The platform is a single Rust workspace serving 143 routed surfaces, with a Go gateway in front that holds the rules and
no arithmetic. Every address the gateway answers is answered by the engine: the catalogue at `catalog/services/catalog.yaml`
is generated from the gateway's own route table, says who owns each surface and where its arithmetic runs, and fails the
build when it drifts. Adding a surface means adding it once, to that table and to the crate that owns it.

🗄️ **A store chosen for a ledger, not for a demo:**
Postgres holds a deployment's records and SQLite holds a device's, both behind one semantic store trait
(`docs/decisions/ADR-007-data-storage.md`). Amounts are exact decimals carried as text, and every sum happens in Rust, so a
Book totals identically on a laptop, a phone and a server. Neo4j still works behind the same trait and is deliberately not
extended: the record shape is always one short hop, which is what a relational store is for.

🛡️ **Robust Authentication & Role-Based Access Control (RBAC):**
Ensures secure access with OAuth2/OIDC, JWTs, and Multi-Factor Authentication. A granular RBAC system, coupled with Capability-Based Security, enforces the Principle of Least Privilege, defining precise access based on user roles and financial thresholds.

📊 **Comprehensive Accounting Modalities Support (All 24 Types):**
Vimbai is designed to adapt to virtually any accounting need. It supports:
*   **Purpose/Audience:** Financial, Managerial, Tax, Cost, Auditing, Forensic, Governmental, Nonprofit Accounting.
*   **Method/Technique:** Cash Basis, Accrual Basis, Fund, Double-Entry, Single-Entry Accounting.
*   **Industry/Specialization:** Project, Fiduciary, Social/Environmental (ESG), International, Agricultural, Oil & Gas, Bank Accounting.
*   **Niche Types:** Inflation, Human Resource, Lease, Consolidation Accounting.
This adaptability is achieved through configurable Chart of Accounts, flexible entity modeling, and customizable reporting.

📈 **Advanced Reporting & Customizable Dashboards:**
Gain deep insights with an interactive reporting engine. Create custom reports using a drag-and-drop builder, design personalized dashboards with key financial KPIs, and leverage graph-native queries for dynamic data visualization.

✅ **Workflow & Approval Management:**
Implement configurable, multi-step approval processes for critical financial transactions, expenses, and capital projects. Ensure governance and maintain a transparent, auditable history of all financial decisions.

🌐 **Integrations, and one that is not there:**
POS integration ships (`/pos-integration`, a till that records sales into the ledger). CRM, e-commerce and payment processing
are not built: Vimbai Pay was decided out of scope before it was written (`docs/decisions/ADR-005-vimbai-pay-not-built.md`),
and the developer platform that would have fronted it is deferred with its trigger recorded (ADR-006). Document input reads
what you already have, rather than pretending to a card gateway.

🔒 **Immutable Audit Trail & Financial Data Versioning:**
Every financial transaction, system action, and user modification is recorded in a tamper-proof, time-stamped immutable log. Data lineage can be traced effortlessly, providing unparalleled transparency and compliance assurance.

📱 **Platform Agnostic:**
Access Vimbai from anywhere. Full functionality is available across web browsers, dedicated desktop applications, and native mobile apps for both Android and iOS, optimized for a consistent and intuitive user experience.

## Service status

Every service the gateway routes is served by the Rust engine, and there is no
Python left in the repository to fall back to. The calculator sources are not kept
beside the ports any more: their answers are pinned as captures under
`rust/apps/api-server/tests/parity`, so a port is tested against what the old
service answered rather than against a copy of it.

To see what is routed, who owns it and where its arithmetic runs, read
`catalog/services/catalog.yaml`. It is generated by `cargo run -p xtask -- catalog`
from the gateway's route table and `catalog/ownership.json`, and
`rust/xtask/tests/catalog_is_current.rs` fails if it is stale.

## Getting Started

What is being built next, in order, with the exit criteria for each step, is in
[docs/ROADMAP.md](docs/ROADMAP.md).

A detailed design document, outlining the architecture, data models, functional requirements, and technical specifications, is available in the `docs` directory.

[**View Vimbai Design Document V1.5**](docs/Vimbai_Design_Document_V1.5.md)

## Contributing

We welcome contributions! Please refer to the design document for architectural guidelines and the issue tracker for current tasks.

## License

Modified Business Source License 1.1 (BSL 1.1, no conversion period)

## Contact

For questions or support, please contact Samuel Mukandara.

## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.
