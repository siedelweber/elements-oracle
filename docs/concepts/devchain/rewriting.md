# Writing the same transactions into blocks · `proposal:chainrewrite:concept`

## Subject and freedom · `sec:chainrewrite:subject`

**Definition (The subject being rewritten)** · `def:chainrewrite:subject` Fix a valid signed-block history's genesis, configuration, connected initial outputs and faithful selected transaction occurrences, including base and witness bytes; each selected ordinary transaction has distinct inputs. These fixed valid transactions are the comparison's subject, not a condition about another genesis (`def:devchain:graph`), (`def:devchain:locks`), (`fact:chainevidence:roots`), (`fact:chainevidence:spends`).

**Definition (A replacement placement)** · `def:chainrewrite:placement` A replacement placement fixes the selected transaction grouping, order and heights above the fixed genesis, together with the proposed federation context. Completion chooses header times and versions within the time and signalling conditions, rather than receiving a fixed time schedule (`def:chainrewrite:subject`), (`cond:chainrewrite:time-room`), (`cond:chainrewrite:signalling`).

**Definition (A complete block)** · `def:chainrewrite:complete-block` A complete block supplies the coinbase, commitments, header fields, federation fields and proof for its placed transactions; together these added parts are its envelope. The producer satisfies the completion conditions in (`sec:chainrewrite:completion`), including coinbase height (`cond:chainrewrite:coinbase-height`), reward ceiling (`cond:chainrewrite:reward`) and witness commitment (`cond:chainrewrite:witness`), whether the coinbase is new or retained (`fact:chainevidence:coinbase`), (`fact:chainevidence:headers`), (`fact:chainevidence:commitments`), (`fact:chainevidence:authority`).

**Assumption (Rewriting above the fixed genesis)** · `assum:chainrewrite:retranscription` Above the fixed genesis, every finite placement of the selected transactions that meets the placement conditions can be completed into a valid history (`sec:chainrewrite:placement`), (`def:chainrewrite:subject`), (`def:chainrewrite:placement`), (`def:chainrewrite:complete-block`). Selected coinbases and pegs add the obligations of retained coinbases and parent-chain objects (`def:chainrewrite:retained`), (`def:chainrewrite:parent`).

**Construction (Retaining an admissible packing)** · `constr:chainrewrite:retain-packing` Keeping the old transaction groups and compatible completed envelopes is a sufficient packing construction, provided replacement proofs and fields fit the same limits. Regrouping remains allowed, but must budget the entire new envelope and fee-plus-subsidy map anew (`cond:chainrewrite:base-size`), (`cond:chainrewrite:weight`), (`cond:chainrewrite:sigops`), (`cond:chainrewrite:fee-range`), (`cond:chainrewrite:reward-range`).

**Explanation (Limits discharged by the profile)** · `expl:chainrewrite:profile-limits` Required script rules are active from genesis, and pegs and retained coinbases are absent from this profile's selected ordinary history (`proposal:devchain:profile`). Unchanged execution inputs preserve execution (`cor:chainrewrite:preserved-execution`), and the output-name argument excludes overwrite under its stated identity premises (`arg:chainrewrite:no-overwrite`). The completion predicates remain the producer's work for every block (`def:chainrewrite:complete-block`).

**Argument (Why ordinary output names do not recur)** · `arg:chainrewrite:no-overwrite` On this profile unspendable zero-reward coinbase outputs never enter the live set, and repeating an ordinary transaction would repeat its already consumed inputs. With distinct transaction identifiers and no duplicate root occurrences, induction from the connected genesis outputs therefore rules out live-output overwrite; a collision or a different root model removes that argument (`fact:chainevidence:spends`), (`proposal:devchain:profile`), (`def:chainrewrite:subject`).

**Example (A lower height that fails)** · `ex:chainrewrite:height-bound` A nonfinal transaction with height locktime one can be placed at height two but not height one, even when its funding already exists. Preserving dependency order therefore does not remove a height exception (`cond:chainrewrite:height-lock`), (`fact:chainevidence:locks`).

**Definition (Retained coinbases)** · `def:chainrewrite:retained` A retained coinbase is a selected transaction whose bytes completion cannot replace. Its encoded height, fixed reward claims and witness equation constrain the replacement block, and a spend of its outputs must respect maturity (`cond:chainrewrite:coinbase-height`), (`cond:chainrewrite:reward`), (`cond:chainrewrite:witness`), (`cond:chainrewrite:maturity`).

**Caveat (No native parent lock from the coinbase)** · `cav:chainrewrite:no-parent-lock` A retained coinbase's witness commitment constrains its equation, not the containing block's parent hash or every transaction's base bytes (`fact:chainevidence:commitments`), (`def:chainrewrite:retained`). A reader cannot infer a fixed predecessor from that commitment.

**Definition (A parent-chain extension)** · `def:chainrewrite:parent` For a graph containing peg-ins or recognized peg-outs, evaluate the peg predicates against the declared parent evidence and replacement federation history. The operated profile excludes these objects; another chain cannot inherit that exclusion as a proof (`sec:chainrewrite:parent`).

**Corollary (Preserving execution inputs)** · `cor:chainrewrite:preserved-execution` When transaction bytes, ordered spent outputs, genesis, script version, flags and derived budget are unchanged, execution and its local resource result are unchanged. This is a sufficient preservation route, not a claim that different flags always fail (`fact:chainevidence:execution`), (`cond:chainrewrite:execution`), (`cond:chainrewrite:execution-budget`).

**Procedure (Check a proposed placement)** · `alg:chainrewrite:placement-check` Resolve the fixed subject, derive each replacement header's activation and federation state, and check the placement conditions over the ordered transactions (`def:chainrewrite:subject`), (`sec:chainrewrite:placement`). Supply a complete block at each position, applying retained-coinbase and peg obligations where present (`def:chainrewrite:complete-block`), (`def:chainrewrite:retained`), (`def:chainrewrite:parent`). Report a node's acceptance separately from this validity judgement (`cav:chainrewrite:acceptance`).

**Caveat (Validity and node acceptance)** · `cav:chainrewrite:acceptance` A valid transcription may be refused, unavailable or unselected by a particular node because of its clock, index, checkpoints, request filters or retained data. Those facts change what can be used now, not the validity statement (`fact:chainevidence:acceptance`), (`assum:chainrewrite:retranscription`).

**Caveat (Another envelope needs room)** · `cav:chainrewrite:distinct-envelope` The assumption does not prove that increasing every tip time or moving every transaction to another height always works. A distinct completion still needs representable fields, admissible proofs and unchanged applicable predicates (`fact:chainevidence:headers`), (`cond:chainrewrite:proof-size`), (`cond:chainrewrite:hash-flags`).

## Constraints on placement · `sec:chainrewrite:placement`

**Explanation (What actually binds on our chain)** · `expl:chainrewrite:our-limits` On the declared profile, height locks restrict downward movement (`cond:chainrewrite:height-lock`), (`cond:chainrewrite:relative-height`), and the federation's history determines which signing authority must be available (`cond:chainrewrite:votes`), (`cond:chainrewrite:authority`). The table groups these checks with those met by compatible packing, order, times and execution, and those discharged by the profile; meeting a check does not abolish it (`tab:chainrewrite:placement-limits`), (`constr:chainrewrite:retain-packing`), (`expl:chainrewrite:profile-limits`).

**Table (Placement checks on the operated profile)** · `tab:chainrewrite:placement-limits`

|Group|Conditions|
|-----|----------|
|Height restrictions and available federation authority|(`cond:chainrewrite:height-lock`), (`cond:chainrewrite:relative-height`), (`cond:chainrewrite:authority`), (`cond:chainrewrite:votes`)|
|Order, feasible times and completed packing; execution preserved under its premises|(`cond:chainrewrite:unspent`), (`cond:chainrewrite:order`), (`cond:chainrewrite:time-lock`), (`cond:chainrewrite:relative-time`), (`cond:chainrewrite:time-room`), (`cond:chainrewrite:base-size`), (`cond:chainrewrite:weight`), (`cond:chainrewrite:sigops`), (`cond:chainrewrite:fee-range`), (`cond:chainrewrite:reward-range`), (`cond:chainrewrite:execution`), (`cond:chainrewrite:execution-budget`)|
|Declared activation profile and distinct-output argument|(`cond:chainrewrite:height-activation`), (`cond:chainrewrite:signalling`), (`cond:chainrewrite:hash-flags`), (`cond:chainrewrite:occurrences`)|

**Condition (Absolute height lock)** · `cond:chainrewrite:height-lock` A transaction whose height lock is not disabled by final sequences must be placed strictly above that lock (`fact:chainevidence:locks`).

**Condition (Relative height lock)** · `cond:chainrewrite:relative-height` Each enabled height-sequence input must have the required separation from its output's birth height (`fact:chainevidence:locks`).

**Condition (Available signing authority)** · `cond:chainrewrite:authority` The producer must have usable authority to satisfy each required historical or current signing challenge within the admitted proof budget throughout the rewritten part (`fact:chainevidence:authority`).

**Condition (Federation transition history)** · `cond:chainrewrite:votes` The proposed federation history must derive a coherent sequence of required authorities and parameters for the replacement positions; authority to satisfy them is checked separately (`fact:chainevidence:federation`).

**Condition (Absolute time lock)** · `cond:chainrewrite:time-lock` A transaction's active time lock must be satisfied by the applicable finality cutoff, using predecessor median time when CSV is active (`fact:chainevidence:locks`).

**Condition (Relative time lock)** · `cond:chainrewrite:relative-time` Each enabled time-sequence input must have the required separation between the birth predecessor's median time and the spending predecessor's median time (`fact:chainevidence:locks`).

**Condition (Room for the proposed times)** · `cond:chainrewrite:time-room` The finite placement must admit a sequence of representable header times meeting its median-time, optional time-warp and transaction-time constraints. The whole sequence must fit the remaining unsigned 32-bit time range, even when each individual increment would fit (`fact:chainevidence:headers`), (`fact:chainevidence:locks`).

**Condition (Activation by height)** · `cond:chainrewrite:height-activation` A relocated transaction must remain valid under the script rules active at its new height, even when later rules are stricter (`fact:chainevidence:activation`).

**Condition (Activation by signalling)** · `cond:chainrewrite:signalling` Completion must choose header versions whose signalling history yields flags under which every placed transaction is valid; Elements deployment periods use heights (`fact:chainevidence:activation`).

**Condition (Hash-selected script flags)** · `cond:chainrewrite:hash-flags` A replacement hash must not select exceptional script flags that invalidate a selected transaction (`fact:chainevidence:activation`).

**Condition (Unspent ordinary inputs)** · `cond:chainrewrite:unspent` Every ordinary input must resolve to an available, unspent output at the point where it is consumed (`fact:chainevidence:spends`).

**Condition (Output lifetime and overwrite)** · `cond:chainrewrite:occurrences` The replacement history must satisfy native overwrite restrictions without conflating distinct lifetimes sharing an identifier (`fact:chainevidence:spends`).

**Condition (Producer before consumer)** · `cond:chainrewrite:order` Each ordinary input's producer must precede its consumer, including within a block (`fact:chainevidence:spends`).

**Condition (Stripped block size)** · `cond:chainrewrite:base-size` The proposed grouping must leave sufficient stripped-size headroom for a realizable coinbase and header envelope, not merely fit its selected transactions below the block limit (`fact:chainevidence:limits`).

**Condition (Block weight)** · `cond:chainrewrite:weight` The proposed grouping must leave sufficient weight for its witnesses and realizable completion, including the required block proof (`fact:chainevidence:limits`).

**Condition (Signature-operation cost)** · `cond:chainrewrite:sigops` The proposed grouping and its realizable completion must together fit the signature-operation limit under the selected flags (`fact:chainevidence:limits`).

**Condition (Accumulated fee range)** · `cond:chainrewrite:fee-range` The completed block's accumulated per-asset fee map must remain in the permitted amount range (`fact:chainevidence:amounts`).

**Condition (Successful transaction execution)** · `cond:chainrewrite:execution` Every spend must execute successfully with the selected flags and exact ordered spent outputs (`fact:chainevidence:execution`).

**Condition (Per-input execution limits)** · `cond:chainrewrite:execution-budget` Each input's script and witness must remain within the execution limits selected by its version and flags (`fact:chainevidence:execution`).

**Condition (Reward accumulation range)** · `cond:chainrewrite:reward-range` The fee-plus-subsidy map must stay in range even if the coinbase claims less (`fact:chainevidence:amounts`).

## Completing any block · `sec:chainrewrite:completion`

**Condition (Valid block proof)** · `cond:chainrewrite:valid-proof` The completed header must carry a valid proof under the challenge required at that position (`fact:chainevidence:authority`).

**Condition (Height in the header)** · `cond:chainrewrite:header-height` A checked header-height field must equal the block's actual branch height (`fact:chainevidence:headers`).

**Condition (Time after the median)** · `cond:chainrewrite:median` A header's time must exceed its predecessors' median time (`fact:chainevidence:headers`).

**Condition (Time-warp bound)** · `cond:chainrewrite:timewarp` Where enabled, a difficulty-boundary header must satisfy the additional lower bound relative to its parent (`fact:chainevidence:headers`).

**Condition (Representable header time)** · `cond:chainrewrite:time-range` A header timestamp must fit its unsigned 32-bit field; overflow does not make a later time (`fact:chainevidence:headers`).

**Condition (Coinbase first)** · `cond:chainrewrite:coinbase-position` The first transaction of every block must be its coinbase (`fact:chainevidence:coinbase`).

**Condition (One coinbase)** · `cond:chainrewrite:coinbase-unique` No later transaction in the block may be a coinbase (`fact:chainevidence:coinbase`).

**Condition (Coinbase script length)** · `cond:chainrewrite:coinbase-script` The coinbase input script must have a length from two through one hundred bytes (`fact:chainevidence:coinbase`).

**Condition (No coinbase fee output)** · `cond:chainrewrite:coinbase-fee` A coinbase must not contain a native fee output (`fact:chainevidence:coinbase`).

**Condition (Explicit coinbase assets)** · `cond:chainrewrite:coinbase-explicit` Each coinbase output must carry an explicit asset (`fact:chainevidence:coinbase`).

**Condition (Explicit coinbase amounts)** · `cond:chainrewrite:coinbase-amount` Each coinbase output must carry an explicit amount (`fact:chainevidence:coinbase`).

**Condition (Coinbase amount range)** · `cond:chainrewrite:coinbase-range` Each coinbase output amount must remain in native range (`fact:chainevidence:coinbase`).

**Condition (Unspendable zero reward)** · `cond:chainrewrite:coinbase-zero` A zero-valued coinbase output must be unspendable (`fact:chainevidence:coinbase`).

**Condition (No coinbase issuance proofs)** · `cond:chainrewrite:coinbase-input-witness` Coinbase input witnesses must carry no issuance amount or token rangeproofs (`fact:chainevidence:coinbase`).

**Condition (No coinbase peg witness)** · `cond:chainrewrite:coinbase-pegin-witness` Coinbase inputs must carry no peg-in witness (`fact:chainevidence:coinbase`).

**Condition (Null coinbase output witnesses)** · `cond:chainrewrite:coinbase-output-witness` Coinbase output witnesses must be null (`fact:chainevidence:coinbase`).

**Condition (Mandatory reward destination)** · `cond:chainrewrite:destination` Where a mandatory coinbase destination is configured, the completed outputs must satisfy that destination rule (`fact:chainevidence:coinbase`).

**Condition (Transaction root)** · `cond:chainrewrite:merkle` The header's transaction root must match the block's ordered base transactions (`fact:chainevidence:commitments`).

**Condition (No mutated transaction tree)** · `cond:chainrewrite:merkle-mutation` The block's base transaction tree must pass the native mutation check (`fact:chainevidence:commitments`).

**Condition (Witness reserved value)** · `cond:chainrewrite:witness-nonce` A recognized witness commitment must use the required single 32-byte reserved stack item (`fact:chainevidence:commitments`).

**Condition (No uncommitted witness data)** · `cond:chainrewrite:witness-absence` Without the permitted witness commitment, the block must contain no witness data (`fact:chainevidence:commitments`).

**Condition (Actual predecessor)** · `cond:chainrewrite:linkage` Every non-genesis header must name its actual predecessor in the replacement history (`fact:chainevidence:headers`).

**Condition (Admitted header version)** · `cond:chainrewrite:version` Each header must use a version allowed by the active minimum-version rules (`fact:chainevidence:headers`).

**Condition (Current federation parameters)** · `cond:chainrewrite:current-parameters` Each dynamic header must publish the expected full or compact current parameters derived at that position (`fact:chainevidence:federation`).

**Condition (Reserved dynamic bits)** · `cond:chainrewrite:reserved-bits` Dynamic headers must leave the reserved extension bits clear (`fact:chainevidence:federation`).

**Condition (Signing-script proposal form)** · `cond:chainrewrite:proposal-signing` A changed signing-script proposal must have the required native witness-program form (`fact:chainevidence:federation`).

**Condition (Peg-program proposal form)** · `cond:chainrewrite:proposal-peg` A changed fedpeg-program proposal must be native segwit (`fact:chainevidence:federation`).

**Condition (Peg script matches its program)** · `cond:chainrewrite:peg-script-match` A proposed version-zero fedpeg script must hash to its proposed program (`fact:chainevidence:federation`).

**Condition (Permitted peg-script prefix)** · `cond:chainrewrite:peg-script-prefix` A proposed version-zero fedpeg script must not begin with OP_DEPTH (`fact:chainevidence:federation`).

**Condition (Extension-space proposal form)** · `cond:chainrewrite:proposal-extension` Changed extension space must satisfy the enforced PAK-list grammar (`fact:chainevidence:federation`).

**Condition (Block proof size)** · `cond:chainrewrite:proof-size` The header proof must fit the applicable proof-size budget as well as the completed block's resource limits (`fact:chainevidence:authority`).

**Condition (Reward ceiling)** · `cond:chainrewrite:reward` Each coinbase's claims must not exceed its block's fees plus permitted subsidy for each asset (`fact:chainevidence:coinbase`).

**Condition (Witness-commitment equation)** · `cond:chainrewrite:witness` Each recognized coinbase witness commitment must equal the block's native witness-root and reserved-value equation (`fact:chainevidence:commitments`).

**Condition (Coinbase height)** · `cond:chainrewrite:coinbase-height` Where height encoding is enforced, every coinbase must encode its actual block height (`fact:chainevidence:coinbase`).

## Retained coinbases · `sec:chainrewrite:retained`

**Condition (Coinbase maturity)** · `cond:chainrewrite:maturity` A spend of a coinbase output must occur at least one hundred heights after that output's birth (`fact:chainevidence:locks`).

## Parent-chain objects · `sec:chainrewrite:parent`

**Condition (Peg-out authorization)** · `cond:chainrewrite:peg-outs` A recognized peg-out must satisfy the active PAK authorization when enforced (`fact:chainevidence:pegs`).

**Condition (Parent output proof)** · `cond:chainrewrite:pegin-proof` A peg-in must prove its declared parent output under the configured parent, asset and proof rules (`fact:chainevidence:pegs`).

**Condition (Parent confirmations)** · `cond:chainrewrite:pegin-depth` Where depth checking applies, the parent claim must have the required confirmations in the supplied parent state (`fact:chainevidence:pegs`).

**Condition (Parent coinbase maturity)** · `cond:chainrewrite:parent-maturity` Where depth checking applies, a parent-coinbase claim must also meet parent coinbase maturity (`fact:chainevidence:pegs`).

**Condition (Parent claim spent once)** · `cond:chainrewrite:pegin-unique` The replacement history must not claim the same parent outpoint twice (`fact:chainevidence:pegs`).

**Condition (Eligible peg-script window)** · `cond:chainrewrite:pegin-grace` A peg-in's script must belong to the eligible federation grace window at its placement (`fact:chainevidence:pegs`).
