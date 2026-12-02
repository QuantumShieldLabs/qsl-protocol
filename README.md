# QSL Protocol

**Specifications, vectors and Rust implementations for research into post-quantum messaging.**

QSL explores hybrid message-key derivation, sparse post-quantum key agreement and explicit failure/recovery behavior. This repository contains the protocol drafts, conformance inputs, reference implementation and `qsc` client core used by the desktop prototype.

> [!WARNING]
> Research stage. Not independently audited or production-ready. Do not use QSL for safety-critical communications.

Read the [technical whitepaper](docs/public/whitepaper/v1.0.1/whitepaper.md) for a worked Suite-2 message key, a byte-verified CLI trial and the proposed Katzenpost/Pigeonhole transport. The [claim-to-evidence register](docs/public/whitepaper/v1.0.1/claim-to-evidence.md) links each conclusion to its evidence and limits.

## The vault and the planned transport experiment

QSL aims to minimize what an adversary can learn about a conversation. Our proposed messenger combines hybrid post-quantum content encryption with **Katzenpost/Pigeonhole (KP)**. Katzenpost mixes traffic to make timing harder to correlate. Pigeonhole stores encrypted messages for the recipient to retrieve through the mixnet.

In focused Linux development tests reported on November 27, a separate process could recover a completed first identity save or recognize an unfinished one after the original process stopped. Full vault qualification remains open. Once the vault and application prerequisites are ready, the plan is to connect two independent QSL clients over KP and measure storage, device confirmation, retries and restart behavior. The combined application's privacy properties still need separate evaluation.

The [maintainer update](https://quantumshieldlabs.org/progress/#november-update) identifies what was tested and which public revisions a reviewer can inspect. The [delivery-receipt note](https://quantumshieldlabs.org/technology/delivery-receipts/) explains what a sender might learn. The [November 12 report](docs/public/PROJECT_STATUS_2026-11.md) preserves the earlier milestone.

## Choose a starting point

| You want to… | Read |
|---|---|
| Understand the design | [Canonical specifications](docs/canonical/) |
| Assess the evidence | [Public evidence guide](docs/public/INDEX.md) and [claim boundary](docs/public/SUITE2_TRIPLE_RATCHET_CLAIM_BOUNDARY.md) |
| Inspect an implementation | [Rust reference implementation](tools/refimpl/) and [client core](qsl/qsl-client/qsc/) |
| Review expected behavior | [Suite-2 conformance inputs](inputs/suite2/) |
| Contribute | [Contribution guide](CONTRIBUTING.md) |
| Report a sensitive finding | [Security policy](SECURITY.md) |

For a first review, open the [hybrid message-key vector](inputs/suite2/vectors/qshield_suite2_mk_hybrid_vectors_v1.json). Start at `S2-MK-ACCEPT-0001` and follow its `spec_refs`. The same file has two cases where changing a chain-key input should produce `REJECT_S2_MK_MISMATCH`.

## Design at a glance

QSL uses four presentation labels: **Contact Capsule** for invitation data, **Key Continuity** for key evolution, **Commit Path** for durable delivery requirements, and **Quiet Transit** for proposed metadata and timing research. The [vocabulary guide](docs/public/QSL_VOCABULARY.md) defines their scope and maturity. These labels do not rename algorithms or establish new security guarantees.

**Suite-2 is a research-stage Triple-Ratchet-style hybrid messaging design.** It specifies classical and post-quantum message-key chains combined for application encryption. Periodic key-agreement events refresh the post-quantum state while message-key chains advance between exchanges. The specifications define the key schedule, authentication, ordering and rejection rules.

| Design area | Review question |
|---|---|
| Hybrid key derivation | Which secrets contribute to each message key, and under which compromise assumptions? |
| Key-refresh transitions | What authenticates an epoch change, and what happens after loss or reordering? |
| Durable state | Which commit authorizes external output, and which bytes must a retry preserve? |
| Untrusted input | What bounds parsing, skipped keys, work and retained state? |
| Metadata | Which identifiers, lengths, timings and access patterns remain visible? |

Start with DOC-CAN-003 and DOC-CAN-004 in the canonical directory. Architecture terminology describes a construction; it does not establish a complete security proof or release readiness.

Research lineage: the drafts use *Sparse Continuous Key Agreement (SCKA)*, a term introduced by [Auerbach et al. (USENIX Security 2025)](https://www.usenix.org/conference/usenixsecurity25/presentation/auerbach). QSL's specific construction must be assessed against its own specifications, implementation and evidence.

## Evidence and maturity

The repository publishes vectors, negative-path tests and bounded formal/model work. The [release-readiness map](docs/public/RELEASE_READINESS_EVIDENCE_MAP.md) records their scope and gaps; [traceability](TRACEABILITY.md) connects requirements to artifacts.

Read evidence against its named revision, configuration and assumptions. A passing test or bounded symbolic result does not establish computational composition, implementation equivalence, side-channel freedom or production safety. Historical reports are retained with their original scope.

The [v0.2.1-draft release entry](https://github.com/QuantumShieldLabs/qsl-protocol/releases/tag/v0.2.1-draft) records a January 2026 documentation update. Use the [current status](https://quantumshieldlabs.org/progress/) for subsequent research progress.

The desktop prototype has a separate feature status. A core-library or CLI experiment is not evidence that the desktop can perform the same operation. See [qsl-desktop](https://github.com/QuantumShieldLabs/qsl-desktop).

## Repository map

```text
docs/canonical/      Protocol specifications
docs/public/         Evidence navigation and claim boundaries
inputs/suite2/       Conformance inputs
tools/refimpl/       Rust reference implementation
qsl/qsl-client/qsc/  Client core and laboratory CLI
formal/             Bounded models and analysis
```

`qsc` is a laboratory and operator interface. Its commands and test affordances are not the desktop product specification. Follow the [reviewer and developer reading paths](START_HERE.md) before running experiments.

## Contribute to the evidence

We welcome specification ambiguities, reproducible bugs, missing negative cases and independent implementation work. Include the affected revision and enough context to reproduce a result. Discuss protocol or implementation changes before starting a large PR; accepted interfaces and review requirements still apply.

See [CONTRIBUTING.md](CONTRIBUTING.md), [SUPPORT.md](SUPPORT.md) and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md). Report vulnerabilities privately through [SECURITY.md](SECURITY.md).

## Related components

[Desktop prototype](https://github.com/QuantumShieldLabs/qsl-desktop) · [Relay](https://github.com/QuantumShieldLabs/qsl-server) · [Encrypted-object service](https://github.com/QuantumShieldLabs/qsl-attachments)

## License

`AGPL-3.0-only`. See [LICENSE](LICENSE). Service or support offerings do not change the license on this source.
