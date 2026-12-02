# Evidence for the chain concept · `reg:chainevidence:sources`

## Evidence statements · `sec:chainevidence:statements`

**Preamble (What these locators establish)** · `pref:chainevidence:scope` The line locators establish what inspected source says; the separately identified public changes are limited to their stated subjects. Neither provides an audit of a running daemon or admission of an unbuilt signing interface (`cav:practice:repository-boundary`), (`open:chaincap:admission`), (`fact:chainevidence:proof-caches`).

**Fact (Transactions and asset names)** · `fact:chainevidence:identity` Ordinary spending references earlier outpoints, and issuance derives asset identifiers from transaction data rather than a containing-block hash (`tab:chainevidence:source-locations`).

**Fact (Configured genesis roots)** · `fact:chainevidence:roots` Genesis and configuration determine connected initial outputs, while the initial signing arrangement participates in the custom genesis construction (`tab:chainevidence:source-locations`).

**Fact (Height and time predicates)** · `fact:chainevidence:locks` Absolute finality, relative separation and coinbase maturity are contextual checks outside transaction-input script execution (`tab:chainevidence:source-locations`).

**Fact (Flags selected from history)** · `fact:chainevidence:activation` Script flags depend on buried activations, signalled deployments and configured exceptional hashes; Elements version-bit periods use heights (`tab:chainevidence:source-locations`).

**Fact (Native spend and lifetime checks)** · `fact:chainevidence:spends` Connection consumes ordinary outputs and prevents incompatible spends on one branch, while identifier-overwrite guards depend on state and historical rules (`tab:chainevidence:source-locations`).

**Fact (Completed block resources)** · `fact:chainevidence:limits` Native block validity checks stripped size, weight and signature-operation cost, including completion and applicable witnesses (`tab:chainevidence:source-locations`).

**Fact (Amounts and reward maps)** · `fact:chainevidence:amounts` Explicit output totals and accumulated fee/reward maps have native range bounds, and a coinbase may claim less than available fees (`tab:chainevidence:source-locations`).

**Fact (Header proofs)** · `fact:chainevidence:authority` Static or dynamic block validation checks a header proof against its required challenge and proof-size limit (`tab:chainevidence:source-locations`).

**Fact (Epoch state)** · `fact:chainevidence:federation` Native federation state derives transitions from epoch votes and emits full or compact current parameters according to branch position (`tab:chainevidence:source-locations`).

**Fact (Transaction-input execution)** · `fact:chainevidence:execution` Execution receives the transaction, ordered spent outputs, input context, flags and genesis, not the containing block's parent hash or current height (`tab:chainevidence:source-locations`).

**Fact (Coinbase form and reward)** · `fact:chainevidence:coinbase` Coinbases have separate asset, amount, witness and output-form predicates, with a height prefix when enforced and a per-asset reward ceiling (`tab:chainevidence:source-locations`).

**Fact (Base and witness commitments)** · `fact:chainevidence:commitments` The base root and Elements witness-only commitment are separate equations, and equal witness values alone need not identify transaction bases (`tab:chainevidence:source-locations`).

**Fact (Native header context)** · `fact:chainevidence:headers` Headers carry predecessor linkage and bounded time fields, with median-time, version and optional height checks (`tab:chainevidence:source-locations`).

**Fact (External claims)** · `fact:chainevidence:pegs` Peg-ins combine parent evidence, confirmation depth and claim uniqueness with eligible federation scripts, while recognized peg-outs can require PAK authorization (`tab:chainevidence:source-locations`).

**Fact (Custom defaults are not every profile)** · `fact:chainevidence:profile` Custom parameters permit deployment overrides and immediate dynamic federation, but default to a parent chain and leave Simplicity inactive (`tab:chainevidence:source-locations`).

**Fact (Reissuance authorization)** · `fact:chainevidence:issuance` Reissuance uses a spent token whose asset generator matches the supplied nonzero blinder, so a key alone cannot replace a missing token opening (`tab:chainevidence:source-locations`).

**Fact (Ordinary pool fees)** · `fact:chainevidence:relay` Pool admission counts policy-asset fees against configured relay and pool thresholds, although block accounting can carry fees in multiple assets (`tab:chainevidence:source-locations`).

**Fact (Finding transactions is not finding every spend)** · `fact:chainevidence:lookup` The daemon can retrieve indexed transactions, but this operation does not enumerate every script match or every spender of an output (`tab:chainevidence:source-locations`).

**Fact (The live-output scan)** · `fact:chainevidence:scan` The native descriptor scan walks the live unspent set, collects all script matches and reports its snapshot's block and completion status. Confidential outputs may be returned as commitments rather than amounts or asset identifiers (`tab:chainevidence:source-locations`).

**Fact (Script filters locate candidate blocks)** · `fact:chainevidence:filters` Basic block filters include nonempty non-OP_RETURN output scripts and spent nonempty scripts, while descriptor scanning of those filters locates possibly relevant blocks for subsequent inspection. It requires the block-filter index; matches may be false positives and an incomplete scan establishes no absence (`tab:chainevidence:source-locations`).

**Fact (The identified public proof-cache changes)** · `fact:chainevidence:proof-caches` The four identified public changes concern binding range-proof cache keys to asset and script, delimiting proof-cache key fields, testing those keys, and adding a range-proof cache switch. This records their stated subjects and order, not an inspection of their implementations or confirmation that the operated fork contains them (`tab:chainevidence:source-locations`).

**Fact (Branch replacement)** · `fact:chainevidence:branch` Reorganization disconnects and reconnects blocks, so a transaction observed at depth on one branch need not remain on the selected branch (`tab:chainevidence:source-locations`).

**Fact (Acceptance beyond validity)** · `fact:chainevidence:acceptance` Header/block acceptance also consults node clock, known-parent/index state and request filters independently of transaction execution (`tab:chainevidence:source-locations`).

## Source locations · `sec:chainevidence:locations`

**Explanation (Reading the source register)** · `expl:chainevidence:locations` Line numbers refer to the Elements source at commit 21e8aea70d62a3ec1d48cd84e837d175985aec93, except for the row that identifies separate public commits and files without line claims. Each row cites its own fact; the separate-commit row records the stated change subjects, while the other rows locate inspected source (`pref:chainevidence:scope`), (`fact:chainevidence:proof-caches`).

**Table (Source locations)** · `tab:chainevidence:source-locations`

|Fact|Source locations|
|----|----------------|
|(`fact:chainevidence:identity`)|src/primitives/transaction.cpp:80–129; src/issuance.cpp:23–97|
|(`fact:chainevidence:roots`)|src/kernel/chainparams.cpp:65–95,1124–1227; src/validation.cpp:2780–2792; src/coins.cpp:82–137|
|(`fact:chainevidence:locks`)|src/consensus/tx_verify.cpp:19–116,228–235; src/validation.cpp:4890–4919; src/consensus/consensus.h:19; src/primitives/transaction.h:124–141|
|(`fact:chainevidence:activation`)|src/validation.cpp:2686–2733; src/versionbits.cpp:10–110|
|(`fact:chainevidence:spends`)|src/coins.cpp:82–105; src/consensus/tx_check.cpp:39–48; src/consensus/tx_verify.cpp:192–241; src/validation.cpp:2872–2956,3014–3090|
|(`fact:chainevidence:limits`)|src/validation.cpp:4587–4620,4940–4952,3062–3069; src/consensus/consensus.h:13–21|
|(`fact:chainevidence:amounts`)|src/consensus/amount.h:15–27; src/consensus/tx_check.cpp:23–37; src/consensus/tx_verify.cpp:243–254; src/validation.cpp:3112–3123|
|(`fact:chainevidence:authority`)|src/block_proof.cpp:13–65; src/primitives/block.cpp:24–54|
|(`fact:chainevidence:federation`)|src/dynafed.cpp:7–126; src/validation.cpp:4679–4759|
|(`fact:chainevidence:execution`)|src/validation.cpp:2381–2391,2454–2509,2981–2986; src/script/interpreter.cpp:2833–2949,3017–3178,3186–3364|
|(`fact:chainevidence:coinbase`)|src/consensus/tx_check.cpp:51–60; src/validation.cpp:2818–2831,4592–4599,4912–4931; src/confidential_validation.cpp:425–450|
|(`fact:chainevidence:commitments`)|src/validation.cpp:4473–4557; src/consensus/merkle.cpp:45–92; src/primitives/transaction.cpp:105–129|
|(`fact:chainevidence:headers`)|src/validation.cpp:4818–4881,4983–5003; src/primitives/block.h:210–220|
|(`fact:chainevidence:pegs`)|src/pegins.cpp:145–384,459–502; src/primitives/pak.cpp:185–209; src/validation.cpp:2996–3012|
|(`fact:chainevidence:profile`)|src/kernel/chainparams.cpp:150–199; src/kernel/chainparams.cpp:775–815,1041–1080,1240–1263; src/consensus/params.h:97|
|(`fact:chainevidence:issuance`)|src/issuance.cpp:23–63; src/confidential_validation.cpp:106–145,226–305|
|(`fact:chainevidence:relay`)|src/validation.cpp:730–744; src/policy/policy.h:35–70; src/validation.cpp:1131–1132,1176–1191; src/confidential_validation.cpp:425–450|
|(`fact:chainevidence:lookup`)|src/rpc/rawtransaction.cpp:329–342,413–443|
|(`fact:chainevidence:branch`)|src/validation.cpp:3839–3919|
|(`fact:chainevidence:acceptance`)|src/validation.cpp:4818–4881,4957–5003,5174–5197|
|(`fact:chainevidence:scan`)|src/rpc/blockchain.cpp:2347–2374,2445–2638|
|(`fact:chainevidence:filters`)|src/blockfilter.cpp:185–206; src/rpc/blockchain.cpp:2694–2740,2882–2930; src/init.cpp:533–537|
|(`fact:chainevidence:proof-caches`)|Public commits in order: c26d719c29a40da280a825b25657e9c3d8bc7d99; b0a275281ee5bfd789b832027fe6d5532273eb74; 5e5f8e613329a493d062f6cb0c74235d8ddc6114; 53167b1f452f9cdf96b1ec4af7fed613ba772c95. Files: src/script/sigcache.cpp; src/script/sigcache.h; src/init.cpp; src/test/sigcache_tests.cpp; src/test/CMakeLists.txt|
