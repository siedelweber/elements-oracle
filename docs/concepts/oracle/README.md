# The oracle's two domains · `guide:domains:entry`

## One history, two ways to its answers · `sec:domains:picture`

**Intuition (One subset, two routes to its answers)** · `intuit:domains:picture` Imagine two lines through a history of transactions: the lineage's handles lead towards a marker, while each token follows the outputs through which its unit passes. Their meetings determine which tokens are recognized, which burns count and which declarations supply keys (`recall:devchain:handle`), (`recall:devchain:marker-subset`). Evaluation establishes those answers from chain evidence. A caller can then ask for particular stored answers, or work through public documents to obtain the answers independently. Keeping an answer connected to its reasons is the purpose of both routes (`goal:practice:answer-with-reasons`).

**Explanation (Following the two routes)** · `expl:domains:routes` The diagram separates an answer read from the evaluator's projection from an answer reconstructed by the public-document fold. Both routes end in comparisons with values supplied by the consumer; neither comparison proves how those supplied values were obtained (`def:domains:questions`).

**Diagram (From graph to comparison)** · `diag:domains:picture`

```text
marker's selected subset → evaluation → stored values by movement
                                            ├→ answers under a guard ─┐
                                            └→ public documents       │
                                                  → independent fold ─┤
                                                                      ↓
                                                        supplied-value comparisons
```

**Scenario (Agreement is not provenance)** · `scenario:domains:publication` A publication may be consistently encoded and agree with the supplied epoch values while its connection to the chosen chain remains unestablished. Agreement answers a question about those values; it does not supply their provenance (`intuit:domains:picture`), (`cav:oracleanswers:meaning`).

**Definition (Two questions)** · `def:domains:questions` Evaluation asks what a selected movement establishes under the oracle contract. Reading compares supplied values with answers obtained either from guarded keyed lookup or by folding public documents. Only the public-document route is independent of evaluation's working algorithms (`expl:practice:two-questions`), (`spec:oracleread:reading`), (`mot:domains:separation`).

**Decision (Domain ownership)** · `dec:domains:ownership` This repository owns evaluation and reading. The consumer owns extraction of epoch values and per-act word sets, the closure of an epoch and their joint view; those duties do not move into a comparison merely because it accepts their results (`def:domains:questions`), (`[PEERNETWORK-amend:decomposition:domain-types]`), (`[PEERNETWORK-rule:decomposition:oracle-prefix-publisher]`).

**Motivation (Separate working code)** · `mot:domains:separation` The public-document fold provides a second way to obtain the comparison's coordinates without borrowing the algorithms that establish facts from the chain. That separation makes disagreement informative, rather than requiring both routes to repeat the same calculation (`scenario:domains:publication`). Their shared document codecs remain a common dependency, so independence has the limit in (`cav:oracleanswers:shared-types`).

**Decision (Both reading routes)** · `dec:domains:publications` Support Origin, Entry and KeySet beside keyed answers and the movement digest for the same four comparisons (`mot:domains:separation`), (`sec:oracleanswers:comparisons`). Neither route is retired or excluded by the size of its answer. The completed movement binds the publication names; stored delivery and on-demand production must reproduce those names (`proposal:oraclestore:completion`), (`alg:oracleanswers:delivery`).

## Find the question · `sec:domains:route`

**Outlook (Find the question)** · `outlook:domains:route` Begin with the selected graph, scope and evidence (`guide:oraclegraph:concept`). The summary proves what continuation needs (`guide:oraclesummary:concept`), and the store explains historical answers (`guide:oraclestore:concept`). Documents and answers describe the public families and both reading routes (`guide:oracledocs:concept`), (`guide:oracleanswers:concept`). Composition assigns effects and admissions (`guide:composition:oracle`); the register supplies native source grounds (`reg:oracleevidence:sources`). A publication reader can turn straight to documents and answers, while a keyed caller also needs the store's trust boundary (`def:domains:questions`).

**Decision (Other subjects have their own concepts)** · `dec:domains:chain-boundary` Chain operation, supply and grants belong to their chain concepts. Marker construction belongs to this repository too, in a separate concept still to be written; evaluation and reading neither construct nor sign native transactions (`dec:domains:ownership`), (`dec:practice:development-chain`). The future construction must meet the typed boundary in (`dec:composition:purposes`).

**Record (Examination and remaining decisions)** · `rec:domains:completion` The set covers entry, graph, summary, store, documents, answers, composition and native evidence in the home fixed by (`dec:practice:concept-homes`). It offers their arguments, kinds and citations for examination; adopted properties and their decisions are routed by (`obs:practice:current-invariants`), without claiming completion of the concept set (`rule:practice:completion-record`), (`crit:practice:finished-set`). Concrete reliance must state the basis for the law's premise claims; their labels establish none of them (`req:oraclepremise:reliance`). Production also awaits family/profile alignment and foundation, store and result-guard admission (`open:oracledocs:records`), (`open:composition:pattern`), (`open:composition:adapter`), (`open:composition:guard`). Explicit fixtures permit concept and codec work while those admissions remain open.

**Outlook (What the design must supply)** · `outlook:domains:design` The design supplies KeySet's exact wire grammar, canonical record framing and ordering, bounded sorting and staging, native reduction and port types. Those mechanisms implement the meanings fixed here; they cannot settle the open admissions by choosing an encoding (`rec:domains:completion`). Implementation follows the repository's order across all domains (`rule:practice:development-order`).
