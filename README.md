# Elements Oracle · `guide:practice:overview`

**Goal (An answer with its reasons)** · `goal:practice:answer-with-reasons` Elements Oracle is a planned set of Rust libraries for establishing what an oracle says on an Elements chain and reading the documents that publish it. The aim is an answer whose evidence, interpretation and limits can be examined separately; the distinction in (`expl:practice:two-questions`) gives that aim its shape.

**Fact (Present state)** · `fact:practice:present-state` This repository holds concepts, designs, guides and implementations under packages/. The workspace manifest lists the crates that exist; a crate of (`proposal:practice:crate-plan`) that it does not list is a planned responsibility, not an available API. A listed crate offers at most the cuts its finished guides make buildable (`rule:practice:development-order`), and each guide's completion record routes to its cut's scope and limits, including (`rec:rguide:completion`), (`rec:wguide:completion`), (`rec:fguide:completion`) and (`rec:dgrecognize:completion`). Those records describe buildable cuts and their limits, not built code or evidence that a supplied value is authenticated.

## Two questions · `sec:practice:two-questions`

**Scenario (A published answer)** · `scenario:practice:published-answer` Suppose a publication gives a token's burned amount and declared words. Its documents may agree with one another while their connection to a particular chain remains unestablished. Reading those documents and establishing that connection answer the different questions in (`expl:practice:two-questions`).

**Explanation (Evaluation and reading)** · `expl:practice:two-questions` Evaluation reads chain evidence under the oracle's law to establish commitments, burned amounts and declared words (`spec:oraclelaw:contract`), with the basis in (`assum:practice:evaluation-basis`). Reading compares the values the consumer supplies for one of its epochs with those results (`spec:oracleread:reading`). An epoch is the consumer's grouped record of acts and amounts. The results reach the reading either as stored answers or through the published documents (`def:domains:questions`). Neither comparison nor evaluation validates the chain or the epoch's calculation, as (`scenario:practice:published-answer`) illustrates; the responsibilities are separated in (`proposal:practice:crate-plan`).

**Assumption (The evaluator's basis)** · `assum:practice:evaluation-basis` Evaluation relies on a valid containing branch and authentic configuration, fresh outputs and nonrepeating issuance operands, binding identifiers and sound proofs, isolated token supply and the qualified covenant law that preserves the lineage's handles (`spec:oraclepremise:claims`). Each reliance identifies its applicable claims and distinguishes assumptions from what its evidence establishes; isolation must be established before unique-unit consequences are used (`req:oraclepremise:reliance`), (`claim:oraclepremise:isolation`). Decoding a daemon's bytes or finding that a publication agrees with itself establishes none of these. That limits the offer in (`cav:practice:repository-boundary`).

**Proposal (Six responsibilities)** · `proposal:practice:crate-plan` The six libraries planned in (`tab:practice:oracle-crates`) separate evaluation, reading and construction; the oracle concept's crate decision assigns all six (`dec:composition:crates`). Evaluation and reading answer (`expl:practice:two-questions`), and construction is the separate responsibility that decision adds. Implementation still follows (`rule:practice:development-order`).

**Table (Planned oracle crates)** · `tab:practice:oracle-crates`

|Planned crate|Responsibility|
|-------------|--------------|
|oracle-reading-types|Publication values, documents and their names|
|oracle-reading|Pure document fold, preparation and comparisons|
|elements-witness-types|Native chain evidence values and read-port operands|
|elements-oracle|Evaluation kernel, branch state and the driver that obtains and retains evidence-based results|
|elements-operations|Bounded exchanges with an Elements daemon using the credential received from operations credential management for each exchange, without a durable copy|
|elements-construction|Common issuance, movement and declaration coordinator; requests and validators, purpose boundary, locator orchestration, reservations, correlation and construction outcomes|

## The surrounding system · `sec:practice:surroundings`

**Setting (Consumer and chain)** · `setup:practice:dependencies-and-consumer` Elements chains are the subject of evaluation, and an Elements daemon is the planned source of native evidence. The intended consumer, peer-network-rs, would connect these libraries to its epoch values, application and storage. The meanings belong to the oracle's law and reading here (`spec:oraclelaw:contract`), (`spec:oracleread:reading`); the consumer's imported labels identify its operand, identity, storage and composition boundaries (`fact:practice:imported-registry`). The package manifests record each crate's dependencies; none is an external package, and no daemon, wallet or consumer-store integration is implemented here (`reg:rguide:crates`), (`reg:wguide:crates`), (`reg:fguide:modules`), (`reg:dgrecognize:modules`).

**Decision (Development chains)** · `dec:practice:development-chain` This repository will operate standing and fresh development chains for integration. People may connect and ask for test assets; there is no promise that a chain is available. The concept belongs here and covers block production, supply and grants, with keys in the consumer's wallet and durable state through its storage interface (`setup:practice:dependencies-and-consumer`). The planned devnet-types and devnet crates carry that domain; elements-operations gains separate construction and write capabilities. Their definitions belong in the concept set (`rule:practice:development-order`), with the assurance limit in (`cav:practice:repository-boundary`).

**Caveat (Scope of the offer)** · `cav:practice:repository-boundary` The libraries are not a wallet or a database service, and the planned chain operation is no audit of the Elements daemon or promise of production assurance. A development-chain result remains subject to its stated basis, just as the evaluator's result does under (`assum:practice:evaluation-basis`).

## How it grows · `sec:practice:growth`

**Outlook (From meaning to implementation)** · `outlook:practice:development-order` All domains grow through concepts, designs and guides (`rule:practice:development-order`). Completion means more than files existing (`crit:practice:finished-set`). Document homes are fixed by (`dec:practice:concept-homes`); the code home and toolchain are fixed by (`dec:practice:code-home`). These two documents introduce that work; they finish none of its stages.

**Note (Changing this repository)** · `rem:practice:contributing-route` [CONTRIBUTING.md](CONTRIBUTING.md) explains how to change the work while keeping its reasons visible (`guide:practice:contributing`). The insight in [AGENTS.md](AGENTS.md), that choosing a statement's kind is part of understanding it, applies to this prose as much as to the domain documents (`intuit:foundation:kind-is-the-thinking`).

**Fact (Licences)** · `fact:practice:licences` First-party code is licensed under AGPL-3.0-only in [LICENSE-CODE](LICENSE-CODE). First-party documentation is dedicated under CC0-1.0 in [LICENSE-DOCS](LICENSE-DOCS).

**Credit (Imported documentation)** · `credit:practice:import-origin` The label exports described in (`fact:practice:imported-registry`) come from peer-network-rs's and descriptor-wallet's CC0 documentation. The first-party scope of (`fact:practice:licences`) does not turn imported text into this repository's authorship.
