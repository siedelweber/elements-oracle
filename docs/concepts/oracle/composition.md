# Callers, effects and owned decisions · `guide:composition:oracle`

## Libraries and their callers · `sec:composition:libraries`

**Decision (Five crate responsibilities)** · `dec:composition:crates` oracle-reading-types owns public families, oracle-reading their fold/preparation/comparisons, elements-witness-types native values and ChainReads, elements-oracle the kernel/driver/projection port, and elements-operations daemon exchanges using the credential received from operations credential management for each exchange without keeping a durable copy (`dec:domains:ownership`), (`dec:chainops:configuration-home`).

**Definition (Adapters at the domain boundary)** · `def:composition:adapters` An adapter, also called a shim, implements a typed port through the consumer's storage or the daemon transport. ChainReads names the witness domain's read-only native-evidence port (`dec:composition:crates`). Composition has its common definition in (`def:chaincap:composition`): it joins these libraries and drives their effects without acquiring their meanings or private keys.

**Explanation (Read the dependencies upwards)** · `expl:composition:edges` Each working library uses the types beneath it, while composition supplies implementations of the ports beside it. Consumer epoch types stay outside both oracle domains; extraction happens before plain comparison values cross that boundary (`dec:composition:crates`), (`def:oracleanswers:roles`).

**Diagram (Dependencies and callers)** · `diag:composition:edges`

```text
consumer composition, adapters and view
    oracle-reading             elements-oracle        elements-operations
          │                      │       │                     │
          └→ oracle-reading-types ┘       └→ elements-witness-types ←┘
                       │                          │
                       └──── shared foundations ──┘
```

**Argument (What merging would lose)** · `arg:composition:separation` Merging type domains forces native evidence into publication reading, merging working crates loses algorithmic independence, and merging operations imports transport, daemon exchange and use of the credential received from operations credential management, not a durable copy of it; projection retention itself needs no extra crate (`dec:composition:crates`), (`rule:chainnode:adapter`).

**Proposal (Pure kernel, driving shell)** · `proposal:composition:kernel-boundary` Keep kernel decisions over checked supplied values pure, with a driver that obtains bounded inputs, asks for projected facts, stages changes and exposes only established completions (`thm:oraclesummary:advance`), (`postc:oraclestore:visible`).

**Decision (Port ownership)** · `dec:composition:ports` ChainReads belongs to witness-types and the projection port to elements-oracle, with the consumer constructing or implementing adapters; files and a memory store can serve the same questions offline (`dec:composition:crates`).

**Decision (Polling and cancellation)** · `dec:composition:polling` Composition polls the adapters' futures and owns cancellation of each evaluation it drives. Operations owns transport deadlines and joined work. Adapters may serialize overlapping requests without imposing a runtime on the kernel (`dec:composition:ports`).

**Rule (Classify a cancelled effect)** · `rule:composition:cancellation` Before staging, drop preparation; after writes may have begun, obtain classified completion or retain uncertainty and drain before custody changes, never infer rollback from a dropped future (`proto:oraclestore:uncertain`).

**Requirement (Do not hold the store while awaiting chain evidence)** · `req:composition:evidence-wait` A suspended preparation owns its scratch facts and continuation but holds no store read or transaction while waiting for external evidence (`proposal:composition:kernel-boundary`).

## Support, versions and availability · `sec:composition:versions`

**Precondition (Support before acquisition)** · `pre:composition:support` Composition can learn implemented interpretations and the scope of a retained movement before acquiring operands; a mismatch is unavailable and never silently replaced by an implemented interpretation (`def:oraclegraph:version`), (`req:oraclepremise:reliance`).

**Rule (Changes of meaning and bytes)** · `rule:composition:versions` Changed meaning or public bytes requires a new interpretation/family version and scope, changed private canonical records a new scope recipe, and purely physical packing or a meaning-preserving executable change neither (`def:oraclegraph:version`), (`prop:oraclestore:determinism`).

**Proposal (First stable families)** · `proposal:composition:stability` Before stability use new namespaces at 0.0.0 for changed reading bytes and coordinate the first stable family release at 1.0.0 with its import, without making another project's release the family version (`rule:composition:versions`), (`[PEERNETWORK-rule:compatibility:document-stamps]`), (`[PEERNETWORK-rule:compatibility:pre-one]`), (`[PEERNETWORK-conv:compatibility:experimental-assignment]`).

**Judgment (Publication mismatch)** · `judg:composition:mismatch` Different public bytes at unchanged scope and retained position are PublicationMismatch, not another valid interpretation of that same position (`prop:oraclestore:determinism`).

**Decision (Earlier readings before stability)** · `dec:composition:earlier-reading` Before the first stable release, an earlier reading version need not remain runnable. Kept bytes and recorded result bases retain their identities; supporting a version's delivery is a separate choice with the requirements in (`cond:composition:old-publications`), not permission to substitute a newer interpretation (`pre:composition:support`), (`[PEERNETWORK-rule:compatibility:pre-one]`).

**Condition (Serving an old publication)** · `cond:composition:old-publications` To serve a retained publication, keep either its stored bytes or its exact family encoder and the canonical records from which to reproduce them. A reader alone cannot regenerate a document. Losing both routes loses availability, not the name retained by an old result; keeping an encoder does not require the old evaluator to remain runnable or admit a second consumer law (`alg:oracleanswers:delivery`), (`[PEERNETWORK-rule:compatibility:pre-one]`).

**Requirement (Separate allowances)** · `req:composition:limits` Charge input, work, temporary storage, memory and output before their consumption, separately for establishment, keyed reading, digest membership and delivery, with named inability rather than a truncated complete result (`req:oraclesummary:no-default`), (`req:oraclestore:pages`).

**Invariant (Missing stays missing in both domains)** · `inv:composition:missing` In both oracle and development-chain operations, an unmet evidence need never becomes an established model value, absence or violation; inability, warranted absence and refusal retain their distinct meanings. Oracle outcomes obey (`judg:oracleanswers:outcomes`) and (`cond:oraclestore:absence`), while chain reads and effects obey (`req:chainops:summary-answers`) and (`req:chainassets:honest-uncertainty`). A warranted absence from either store relies on that store answering as (`open:composition:adapter`) and (`req:chainops:summary-answers`) ask; this invariant does not promise the consumer's admission of those answers. A missing document cannot establish an empty set, and an unknown effect cannot establish no payment. This constrains answering, not progress: fresh aggregate accounting after cache loss remains permitted by (`dec:chainassets:fresh-start`) and makes no claim that earlier activity was absent. Adoption is recorded in (`dec:composition:missing-adoption`).

**Decision (Adopt missing stays missing in both domains)** · `dec:composition:missing-adoption` The repository owner adopts (`inv:composition:missing`) as a property every implementation must preserve, with its stated premises and limits, under (`rule:practice:invariant-adoption`).

**Invariant (Exact amounts remain in their asset)** · `inv:composition:exact-amounts` Every amount is a whole number in its asset's smallest units; no amount is rounded, wrapped or summed across distinct assets. Oracle gross and frame comparison retain exact integer meaning under (`def:oraclelaw:gross`) and (`cond:oracleread:frame`); chain stock and preparations keep the asset grouping of (`def:chainassets:plan`) and (`rule:chainops:aggregate-count`). Exact integer operations and explicit asset roles preserve these meanings; an insufficient representation or allowance yields refusal or inability, never an approximate successful value (`req:composition:limits`). This imposes no fixed upper bound on cumulative gross and changes no native transaction bound (`calc:chainassets:amounts`). Adoption is recorded in (`dec:composition:exact-amounts-adoption`).

**Decision (Adopt exact amounts remain in their asset)** · `dec:composition:exact-amounts-adoption` The repository owner adopts (`inv:composition:exact-amounts`) as a property every implementation must preserve, with its stated premises and limits, under (`rule:practice:invariant-adoption`).

**Decision (Stop at the working-memory ceiling)** · `dec:composition:cache-stop` When the operation cannot proceed within its working-memory allowance, stop with the named inability; do not replace the limit with repeated recomputation (`req:composition:limits`), (`cex:oraclesummary:cold`). No partial movement becomes visible, and already completed answers remain established (`postc:oraclestore:visible`). This resource stop is not a permanent scope stop for a contradicted premise (`proposal:oraclestore:reliance-stop`).

## Effects and recovery · `sec:composition:effects`

**Decision (Read effects and separate write capabilities)** · `dec:composition:operations` Operations owns untrusted daemon exchanges, receiving and using the daemon connection/login credential from operations credential management for each exchange without keeping a durable copy (`dec:chainops:configuration-home`), while evaluation can reach only reads; native construction and purpose-specific writes/signing remain separate capabilities of their own concepts (`dec:composition:ports`).

**Rule (Observation without secret leakage)** · `rule:composition:observation` Keep observable values and failures at their operation owners, credentials in explicit loans, and spans without library-owned sinks or invented cross-domain log identities (`dec:composition:operations`), (`[PEERNETWORK-inv:observe:secret-boundary]`), (`[PEERNETWORK-rule:observe:spans]`).

**Decision (Purpose-typed boundary)** · `dec:composition:purposes` Each signing domain has a closed purpose sum fixing scheme and prepared-message form, with exhaustive wallet mapping belonging to composition. The marker concept assigned by (`dec:domains:chain-boundary`) must supply its Marker purpose and preparation rules. Evaluation and reading hold no such capability (`outlook:composition:construction`).

**Warning (A valid signature can sign the wrong act)** · `warn:composition:blind-signing` The wallet does not interpret our prepared package, so wrong preparation can spend the purpose's funds under a valid signature; inspecting the complete attempted native act before signing and its eventual chain effect is where this danger is seen (`dec:composition:purposes`).

**Caveat (Types do not assign the right key)** · `cav:composition:capabilities` A purpose type excludes foreign-domain requests but cannot prove key assignment or coverage of the intended native message; the marker concept must settle those without a generic digest bypass (`dec:composition:purposes`).

**Precondition (Sources outside the projection)** · `pre:composition:rebuild` Rebuild needs the selected scope and movement discovery outside the lost store, retrievable required chain evidence and a stated basis for the applicable premise claims. Missing archives leave rebuild unable rather than making an empty projection true (`cond:oraclesummary:evidence`), (`req:oraclepremise:reliance`).

**Procedure (Resume by demand)** · `alg:composition:resume` Establish support, custody and stop status for a completed movement before using it. Renew evidence for its place of use and the applicable premises over that whole branch, then fetch the entries the next preparation asks for; local changes form the working view over that predecessor (`cor:oraclestore:history`), (`pf:oraclesummary:update`). Retain useful cache state when changing branches without deleting the former branch's established versions.

**Procedure (Rebuild from evidence)** · `alg:composition:rebuild` Complete movements from issuance in predecessor order, parallelizing independent acquisition, hashing and ready classification while keeping shared windows and completion ordered; the first fully completed movement is the first useful answer (`pre:composition:rebuild`), (`thm:oraclesummary:advance`).

**Caveat (Arithmetic is not throughput evidence)** · `cav:composition:rebuild-time` At hypothetical end-to-end rates of 1,000, 10,000 or 100,000 transactions/s, a billion transactions takes 11.57 days, 27.78 hours or 2.78 hours, before catch-up arrivals. No such rate is established: the records and bytes introduced by each transaction also determine the work (`recall:oraclestore:capacity`).

**Warning (Equal package names can hide different code)** · `warn:composition:source-identity` Root-only patches, transitive source mismatches and equally versioned duplicate foundation or crypto crates can break shared type identity, detectable by examining both resolved dependency graphs rather than assuming compilation proves common provenance (`dec:composition:crates`).

## Decisions that still have an owner · `sec:composition:admission`

**Open Question (Pattern and foundation admission)** · `open:composition:pattern` The shared foundations need admission of native grammar and names, collection and sum dependencies, bounded byte-string integers and array bodies. Their owners decide that admission (`ansatz:oraclegraph:envelope`), (`sig:oracledocs:borrows`). Until then use shared envelope/serde support, without writing a second encoder. The code home and toolchain are settled by (`dec:practice:code-home`); a shared foundation's source identity must be settled before work using it (`warn:composition:source-identity`).

**Open Question (Further assertion authority)** · `open:composition:assertions` The adopted evaluator properties have the defining routes in (`obs:practice:current-invariants`); their assertions cite those invariants, not their adoption decisions (`rule:practice:assertion-labels`). Further document-name/reference properties remain for the repository owner to adopt, and no assertion cites an unadopted candidate as authority (`rule:practice:invariant-adoption`).

**Open Question (Concrete store operation admission)** · `open:composition:adapter` The consumer admits bounded staging, freeze, validation and exact completion, ancestor-qualified point coverage, object-piece reads and permanent scope stops as the subject of its adapter design (`[PEERNETWORK-amend:storage:oracle-projection]`). The oracle supplies semantic records and their order (`req:oraclestore:producer-questions`), (`req:oraclestore:exact`); stored Origin and Entry remain subject to (`cond:oraclestore:piece`). Stop visibility and the result guard have joint design admission (`[PEERNETWORK-proto:storage:oracle-result-guard]`), (`open:composition:guard`). The consumer's storage and result owners still decide concrete adapter and keyed-result enablement after shared memory/real-service conformance, custody and library evidence; no implemented port is inferred from semantic admission (`[PEERNETWORK-verif:storage:oracle-projection]`), (`[PEERNETWORK-amend:storage:library-admission]`).

**Open Question (Result guard enablement)** · `open:composition:guard` The consumer admits as design the guard over the original preparation's completed movement, exact operands and warranted absences with coverage, comparison and interpretation, and publication bindings; it also compares the prepared parent and complete completed content (`[PEERNETWORK-proto:storage:oracle-result-guard]`), (`pre:oracleanswers:basis`). The guard observes acknowledged whole-scope stops in the same ordering as lookup and delivery, rather than accepting a stale successful lookup (`proposal:oraclestore:reliance-stop`). The consumer's storage and result owners still admit concrete keyed-result enablement after conformance and library evidence (`[PEERNETWORK-verif:storage:oracle-projection]`), (`[PEERNETWORK-amend:storage:library-admission]`). Until then the design supplies no enabled service beside the public-document route (`dec:domains:publications`). A stop withholds new answers and does not invalidate retained results under their recorded bases (`cav:oraclestore:stop-basis`).

**Decision (Check a restored backup before answering)** · `dec:composition:recovery` A restored backup answers only after it has been checked again, unless it remained in admitted trusted custody (`assum:oraclestore:custody`), (`warn:oraclestore:restore`). Without that custody, re-evaluation establishes the values before their reuse; a successful check does not itself release a contradicted scope's stop (`verif:oraclestore:audit`), (`gate:oraclestore:repair`).

**Open Question (Recovery of a stopped scope)** · `open:composition:recovery` Recovery of a stopped unchanged scope remains the repository owner's decision; its mechanism and renewed reliance stay held until explicitly admitted (`gate:oraclestore:repair`). The consumer separately admits maintenance disposal of defective unestablished staging as design: admission exclusion, classified quiescence and resolution of uncertain completion precede atomic retention of defect evidence and a disposed-attempt tombstone with removal of only that attempt's unestablished staging/freeze rows. This releases no scope stop and preserves established versions and recorded results (`[PEERNETWORK-amend:storage:oracle-staging-disposal]`), (`conv:oraclestore:work-records`). The consumer's concrete maintenance schema and statements still require library admission (`[PEERNETWORK-amend:storage:library-admission]`). Neither admission permits an unchecked restored backup to answer (`dec:composition:recovery`).

**Outlook (Realizing marker construction)** · `outlook:composition:construction` The separate marker concept is finished for design (`rec:marker:completion`); its design will assign the native preparation representation, coverage checks and consumer adapters for preparing movements and obtaining their signing admission (`outlook:marker:design`). Chain production, supply, grants and evaluation supply none of that construction (`dec:domains:chain-boundary`), (`outlook:chaincap:marker-domain`). Nothing here restricts strangers' valid spends of the public handle.
