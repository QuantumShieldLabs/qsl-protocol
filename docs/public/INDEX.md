# Evidence and security status

Last-Updated: 2026-12-19

QSL publishes specifications, tests, analysis and known limits for review. The project remains research-stage, not independently audited and not production-ready.

Read the [current maintainer update](https://quantumshieldlabs.org/progress/) for development results and public source revisions. The [delivery-receipt note](https://quantumshieldlabs.org/technology/delivery-receipts/) explains the planned Katzenpost/Pigeonhole experiment. The [November 12 report](PROJECT_STATUS_2026-11.md) records the earlier milestone.

[Verify a checkout or release](#verify-a-checkout-or-release) · [Browse dated reviews](#find-a-review-by-date) · [Look up a decision](#trace-a-task-to-its-evidence)

## Read the evidence in context

For QSL's public design names and their technical boundaries, see the [QSL vocabulary guide](QSL_VOCABULARY.md).

| Question | Evidence route | Limit |
|---|---|---|
| Where can I trace a claim to the underlying work? | [Technical whitepaper · Edition 2.0](https://quantumshieldlabs.org/whitepaper/technical/) and [claim index](https://quantumshieldlabs.org/whitepaper/technical/#claim-index-and-citation) | Follow the section numbers to the sources and limits of each result. |
| Where can I check an older citation? | [Archived whitepaper · Edition 1.0.1](whitepaper/v1.0.1/whitepaper.md) and [original evidence register](whitepaper/v1.0.1/claim-to-evidence.md) | The register covers the 2 December 2026 edition. |
| What does the protocol specify? | [Canonical documents](../canonical/) | Draft normative text is not implementation evidence. |
| What behavior do vectors cover? | [Suite-2 inputs](../../inputs/suite2/) | A defined category is not evidence that every case executed. |
| Which claims have supporting artifacts? | [Release-readiness evidence map](RELEASE_READINESS_EVIDENCE_MAP.md) | Check the named revision, assumptions and outstanding gaps. |
| What should an external reviewer inspect? | [Review package](EXTERNAL_REVIEW_PACKAGE.md) | A package is not a completed external audit. |
| What may public copy say? | [Claim boundary](SUITE2_TRIPLE_RATCHET_CLAIM_BOUNDARY.md) | Architecture descriptions do not establish production assurance. |
| How did published evidence develop? | [Progress archive](PROGRESS.md) | Use the [technical roadmap](https://quantumshieldlabs.org/progress/roadmap/) for current work and the [website claim matrix](WEBSITE_CLAIM_MATRIX.md) for the scope of public statements. |
| What do the demonstrations establish? | [Demo acceptance criteria](../demo/DEMO_ACCEPTANCE_CRITERIA.md) | Synthetic experiments are not deployment qualification. |
| What is the service boundary? | [Relay and attachment service plan](QSL_SERVER_ATTACHMENTS_PRODUCTION_BOUNDARY_PLAN.md) | A plan does not establish production readiness. |

## Verify a checkout or release

[Verify a checkout](PROVENANCE.md) by tracing its commit to repository history and CI. [Verify a release](SIGNED_RELEASES_RUNBOOK.md#3-consumer-verification-steps) using its signed tag and checksums. The [v0.2.1-draft release notes](https://github.com/QuantumShieldLabs/qsl-protocol/releases/tag/v0.2.1-draft) describe a January 2026 documentation update.

## Find a review by date

The [audit collection](../audit/) contains review plans, intake reports and follow-up assessments. The [September 2026 review archive](../audits/2026-09-03/README.md) groups dated reports on the protocol, desktop and relay with their recommendations. Read each report against the revision and scope it names.

**April 9, 2026 intake reports**

- [Protocol security review](../audit/incoming/2026-04-09_security_batch/QuantumShieldLabs%20_%20qsl-protocol%20%E2%80%94%20Security%20Audit.md)
- [Key transparency verifier](../audit/incoming/2026-04-09_security_batch/KT%20Verifier%20Implementation%20Review%20%E2%80%94%20Audit%20Report.md)
- [ML-DSA-65 timing](../audit/incoming/2026-04-09_security_batch/ML-DSA-65%20Timing%20Oracle%20Profiling%20%E2%80%94%20Audit%20Report.md)
- [Post-quantum KEM decapsulation](../audit/incoming/2026-04-09_security_batch/PQ%20KEM%20Decapsulation%20Failure%20Handling%20%E2%80%94%20Audit%20Report.md)
- [Handshake transcript binding](../audit/incoming/2026-04-09_security_batch/Handshake%20Transcript%20Binding%20Completeness%20%E2%80%94%20Audit%20Report%20%28Follow-Up%20%234%29.md)
- [Nonce uniqueness](../audit/incoming/2026-04-09_security_batch/Audit%20%235%20%E2%80%94%20Nonce%20Uniqueness%20Regression%20Fuzzing.md)
- [Parser fuzzing](../audit/incoming/2026-04-09_security_batch/Audit%20%236%20%E2%80%94%20Parser%20Fuzzing.md)
- [Vault file format](../audit/incoming/2026-04-09_security_batch/Audit%20%237%20%E2%80%94%20Vault%20File%20Format%20Adversarial%20Testing.md)

## Trace a task to its evidence

Use a task ID to connect its scope in [NEXT_ACTIONS.md](../../NEXT_ACTIONS.md), its decision in [DECISIONS.md](../../DECISIONS.md) and its recorded checks in [TRACEABILITY.md](../../TRACEABILITY.md). When GitHub abbreviates a large file, search all three from the root of a local checkout.

Selected 2026 records are grouped by task. The linked reports describe the scope and limits at the time of each change.

| Task | Scope | Decision | Evidence |
|---|---|---|---|
| NA-0110 | Checkout and release provenance | D-0229 | [PR #258](https://github.com/QuantumShieldLabs/qsl-protocol/pull/258) |
| NA-0627 | Symbolic model and assumptions | D-1250 | [Model report](../design/DOC-G4-002_Suite2_DH_PQ_Composition_Symbolic_Analysis_ProVerif_v0.1.0_DRAFT.md) |
| NA-0640 | Service integration test | D-1263 | [Test record](../governance/evidence/NA-0640_as_built.md) |
| NA-0646 | Client library extraction | D-1269 | [Implementation record](../governance/evidence/NA-0646_as_built.md) |
| NA-0648 | Reviewer documentation and dated checks | D-1271 | [July evidence map](RELEASE_READINESS_EVIDENCE_MAP.md) · [Review record](../governance/evidence/NA-0648_as_built.md) |
| NA-0779 | Debug logging | D-1422 | [Record](../governance/evidence/NA-0779_as_built.md) · [Sink tests](../../qsl/qsl-client/qsc/tests/na0779_debug_log_sink_arms.rs) |
| NA-0782 | Dependency and CI maintenance | D-1424 | [Change record](../governance/evidence/NA-0782_as_built.md) |

To find a task outside this selection, substitute its ID below. Search for the decision ID as well when the decision appears in a separate entry.

```sh
git grep -n -F NA-0779 -- NEXT_ACTIONS.md DECISIONS.md TRACEABILITY.md
git grep -n -F D-1422 -- DECISIONS.md TRACEABILITY.md
```

The following operator records document the project’s May 2026 maintenance work. They give historical context for decisions about backups, workflow support and CI polling.

- [NA-0375 · Backup operator response](../governance/evidence/NA-0375_metadata_runtime_off_host_backup_operator_response_required_stop_await_input.md)
- [NA-0376 · Workflow history index](../governance/evidence/NA-0376_qsl_local_ops_codex_workflow_support_history_index_plan.md)
- [NA-0377 · Workflow support authorization](../governance/evidence/NA-0377_qsl_local_ops_codex_workflow_support_implementation_authorization.md)
- [NA-0378 · Fast-forward guard checks](../governance/evidence/NA-0378_qsl_local_ops_qstart_qresume_fast_forward_guard_harness.md)
- [NA-0379 · Bounded CI polling plan](../governance/evidence/NA-0379_qsl_local_ops_bounded_ci_polling_helper_implementation_authorization.md)

## Security properties have different evidence

Content confidentiality, authentication, durability, recovery, forward secrecy, post-compromise behavior and metadata privacy need separate arguments. A relay that cannot decrypt content may still observe identifiers, sizes, timing and access patterns. QSL does not currently establish anonymity or protection against global traffic correlation.

Bounded formal models use stated abstractions. Tests execute specific source and configurations. Neither alone proves the whole application or deployment secure.

## Review and report

Inspect [traceability](../../TRACEABILITY.md) for requirement/evidence links and the repository history for changes since a report. When citing a result, retain its source revision, commands, scope and unresolved limits.

For specification ambiguity or a nonsensitive reproducible issue, follow [CONTRIBUTING.md](../../CONTRIBUTING.md). For a sensitive finding, use [SECURITY.md](../../SECURITY.md) and keep exploit details private.
