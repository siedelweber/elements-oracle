# The marker's part of the graph · `guide:oraclegraph:concept`

## The subject and its identity · `sec:oraclegraph:subject`

**Recall (The marker's subset)** · `recall:oraclegraph:graph` The chain concept recalls the marker and its selected subset from the law; evaluation applies the contract to that subset, without making block placement part of its meaning (`recall:devchain:marker`), (`recall:devchain:marker-subset`), (`def:domains:questions`).

**Definition (Dependency ancestry and handle reach)** · `def:oraclegraph:closures` Anc(m) contains m and the transactions reached by following its ordinary inputs backwards to the configured boundaries. R(m) is the smaller reach obtained by following qualified handles (`recall:oraclegraph:graph`), (`def:oraclelaw:reach`). Selected token paths and windows lie inside Anc(m), but funding ancestry alone enters neither burn counting nor token membership. Neither use of closure means the consumer's closure of an epoch.

**Recall (The domain border)** · `recall:oraclegraph:border` The chain's border supplies native evidence for the selected subset; evaluation owns neither consensus, block production nor availability (`expl:devchain:boundary`).

**Definition (A place and its routed target)** · `def:oraclegraph:use` A good block is the law's selected block b, supplied by its hash as the trusted place of use; its header must still be fetched and checked against that hash. A routed target is the transaction identity selected by the supplied evidence for evaluation, not a claim that it is the latest marker movement (`recall:oraclegraph:border`), (`cav:oraclebridge:route`).

**Definition (Configuration and selection)** · `def:oraclegraph:selection` The chain's locks supply genesis, marker asset μ, one burn asset β and retrievable configuration (`def:devchain:locks`). The oracle's richer selection adds interpretation, constants, the applicable premise claims, reading profile, good block and routed target (`def:oraclegraph:use`), (`def:oraclelaw:constants`), (`req:oraclepremise:reliance`). Interpretation names the selected contract rules and their reading operations. These are plain values of the native-evidence types: equality compares their complete contents, and two burn assets give two selections rather than a sum. Evidence establishing a claim belongs to the use, not to the shared scope.

**Definition (Scope)** · `def:oraclegraph:scope` Scope keeps the selection's rules and configuration, removes its good block and target, and adds the canonical record and naming recipes (`def:oraclegraph:selection`). It identifies the meaning shared by movements evaluated under those rules. Proof instances, custody, limits, the executable pin and caches do not belong to it.

**Non-example (A use is not a scope)** · `nonex:oraclegraph:use` Two proofs at different good blocks can establish the same movement under one scope, while another burn asset or genesis selects another scope rather than another proof of the same subject (`def:oraclegraph:scope`).

**Definition (Interpretation version)** · `def:oraclegraph:version` The complete interpretation identity fixes the interpretation, reading families, profiles and operations (`def:oraclegraph:scope`). Before stability its v0 identifier alone is not that identity: the selected meaning's unversioned magic distinguishes replacements under (`rule:composition:versions`).

## Evidence is established at its use · `sec:oraclegraph:reliance`

**Assumption (Chain premises)** · `assum:oraclegraph:premises` Reliance uses the law's claims for validity at the containing place (`claim:oraclepremise:validity`), configuration and connected beginnings (`claim:oraclepremise:configuration`), fresh output identities (`claim:oraclepremise:fresh-outputs`), nonrepeating issuance operands (`claim:oraclepremise:issuance-operands`), transaction binding (`claim:oraclepremise:binding`), issuance derivation (`claim:oraclepremise:issuance-binding`), commitment and proof soundness (`claim:oraclepremise:commitments`), and source isolation (`claim:oraclepremise:isolation`). Qualified membership and spending rely on (`claim:oraclepremise:qualification`) and (`claim:oraclepremise:spending`); the ancestry consequence used here is (`claim:oraclepremise:ancestry`). The applicable branch premises range over the whole selected branch through the good block, not only the routed ancestors or any sibling. Source isolation must be established before unique continuation is used (`recall:oraclegraph:isolation`); each other premise remains an assumption wherever evidence has not established it for this use. The basis must say which is which (`req:oraclepremise:reliance`).

**Recall (Source isolation)** · `recall:oraclegraph:isolation` Before using unique continuation, establish the issuance's isolation independently; seeing one explicit unit does not do so (`claim:oraclepremise:isolation`), (`rem:oraclepremise:isolation`).

**Remark (An operated-profile warrant)** · `rem:oraclegraph:freshness` For the operated profile, the argument against ordinary live-output overwrite supplies a conditional warrant (`arg:chainrewrite:no-overwrite`). It assumes distinct transaction identifiers and no duplicate root occurrences; it does not establish those premises or discharge the whole freshness claim for another configuration (`claim:oraclepremise:fresh-outputs`).

**Caveat (Daemon replies)** · `cav:oraclegraph:daemon` A daemon tip guides discovery but supplies no good-block premise, and a failed read gives unavailable evidence rather than absence, a marker error or an unknown write effect (`recall:oraclegraph:border`).

**Corollary (Same meaning, another place)** · `cor:oraclegraph:places` Fixed scope and movement ancestry preserve the derived meaning on a justified branch containing the movement (`lem:oraclesummary:ancestors`), (`thm:oraclelaw:unique`). That includes a transcription allowed by the chain's rewriting assumption (`assum:chainrewrite:retranscription`). Each use still needs its own inclusion and applicable premises.

**Counterexample (A sibling proof)** · `cex:oraclegraph:sibling` A valid branch proof for m under b supplies nothing about m under sibling b′ that omits it, even when both branches produce equal public mappings (`cor:oraclegraph:places`).

**Rule (Establish the place of reliance)** · `rule:oraclegraph:reliance` Before applying a branch-validity consequence, authenticate the good block's header and any older header connection, prove target membership and supply the stated basis for each additional premise used (`assum:oraclegraph:premises`), (`req:oraclepremise:reliance`), (`lem:oraclegraph:leaf-domain`).

**Invariant (Evidence at establishment and reliance)** · `inv:oraclegraph:evidence` Every model judgement, where it is established and wherever it is relied on, has sufficient authenticated evidence under the chain and oracle contract of that use, with each use of inclusion or chain-validity consequences justified at its branch or place, and missing evidence is never retained as a value or a violation. This constrains recognition, derivation, reuse and delivery under (`rule:oraclegraph:reliance`) and (`cond:oraclesummary:evidence`): a valid proof at a sibling supplies no inclusion here (`cex:oraclegraph:sibling`). Authentication includes the admitted custody basis for stored established values, not a digest's bare presence (`assum:oraclestore:custody`). A stated assumption remains an assumption under (`req:oraclepremise:reliance`); this obligation neither proves the chain premises nor requires the mathematical projection to wait for its evidence. Adoption is recorded in (`dec:oraclegraph:evidence-adoption`).

**Decision (Adopt evidence at establishment and reliance)** · `dec:oraclegraph:evidence-adoption` The repository owner adopts (`inv:oraclegraph:evidence`) as a property every implementation must preserve, with its stated premises and limits, under (`rule:practice:invariant-adoption`).

## Native documents and their limits · `sec:oraclegraph:native`

**Definition (Native documents)** · `def:oraclegraph:native` TransactionDoc and HeaderDoc hold exactly the bytes from which their native names are computed. They carry no oracle envelope, namespace or schema (`recall:oraclegraph:border`), (`fact:oracleevidence:names`). An output borrows its transaction and identifies its position; a block is an aggregate view rather than another native document family.

**Definition (Base reduction)** · `def:oraclegraph:base` Exact native framing reduces a transaction reply to its base serialization through locktime with witness flag cleared. Input, issuance and output fields remain; witness payloads do not (`def:oraclegraph:native`), (`fact:oracleevidence:base`). What permits evaluation to use that smaller document is the precondition in (`pre:oraclegraph:reduction`).

**Precondition (What reduction relies on)** · `pre:oraclegraph:reduction` Base-only evaluation relies on chain validity and the separately warranted contract premises; it does not validate discarded witnesses, signature coverage or token custody (`assum:oraclegraph:premises`).

**Definition (Checked evidence witnesses)** · `def:oraclegraph:witnesses` Inclusion, route and token-path values are witnesses made by verification. They are not Types made by associating a Doc with its named dependencies; that document association has its meaning in (`recall:oracledocs:association`), while native subjects are defined in (`def:oraclegraph:native`).

**Ansatz (An invented native envelope)** · `ansatz:oraclegraph:envelope` Wrapping native bytes in an oracle envelope or inventing a BlockDoc changes the named subject. The shared document-type foundation must admit native grammar and naming instead (`def:oraclegraph:native`), (`recall:oracledocs:association`).

**Lemma (Leaf and internal-node domains)** · `lem:oraclegraph:leaf-domain` Under the admitted Elements base grammar, a valid nonempty-input/nonempty-output transaction cannot be a 64-byte internal-node preimage, so binding gives membership without authenticating a leaf count (`def:oraclegraph:base`), (`assum:oraclegraph:premises`).

**Proof (The leaf-domain check)** · `pf:oraclegraph:leaf-domain` Nonempty vectors and non-null output asset/value give minimum 11+(32+4+1+4)+(33+9+1+1)=96 bytes, strictly above a 32+32-byte internal preimage; null nonce is allowed, but general-decoder empty-vector forms are excluded (`def:oraclegraph:base`), (`fact:oracleevidence:leaf-size`).

**Caveat (Membership is not position)** · `cav:oraclegraph:ordinal` A root and branch do not authenticate the asserted leaf count or ordinal, so position-dependent uses need separate ordered evidence (`lem:oraclegraph:leaf-domain`).

**Procedure (From a block to a movement)** · `alg:oraclegraph:place` To ask for the latest marker movement at a block place, use an admitted complete scan when that evidence is required. Then ask the projection at the completed movement it identifies (`rule:oraclegraph:reliance`), (`cav:oraclebridge:route`). A routed evaluator establishes its selected prefix and makes no latestness claim merely by following the route.

**Counterexample (The same asset with two origins)** · `cex:oraclegraph:roots` Issuances on sibling branches can spend the same ordinary outpoint with equal contract fields. They then derive one asset name while having different transaction identities (`assum:oraclegraph:premises`), (`fact:chainevidence:identity`). A scope therefore identifies a forest of possible issuance roots, not a unique root.

**Caveat (Valid shape does not promise cheap execution)** · `cav:oraclegraph:shapes` Empty blocks, multiple movements in a block, old joins, many outputs, deep forks and restarts alter work and evidence, not the predicates. Unsupported semantic grammar retains its own outcome; inability to allocate the memory required for supported content panics (`def:oraclegraph:scope`), (`req:composition:limits`). Per-block consensus limits supply no bound on total ancestry, retained state or elapsed execution (`bound:composition:reached-content`).
