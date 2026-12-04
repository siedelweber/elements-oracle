# Preparing an attempt without choosing a signer · `plan:dconstruct:design`

**Definition (An attempt owns its intent)** · `def:dconstruct:attempt` A live declaration attempt retains one immutable request and its checked preparation, with a private invocation-local reference for correlating work. The reference is not a transaction name, durable idempotency key or another operation identity (`conv:ddeclare:operation`). The construction entrypoint has that fixed operation identity, without a caller-selectable operation field. Construction and write capabilities belong to elements-operations, while the domain coordinator's package placement remains (`open:ddeclare:placement`); the consumer cannot pass arbitrary signing bytes through the construction request (`rule:keydeclare:prepare`).

**Schema (Construction operands)** · `schema:dconstruct:request` DeclarationRequest has the fields in (`tab:dconstruct:request`). All values are plain intent until preparation checks them; none is a witness by virtue of its type. NativeSpendIntent and IssuanceIntent are named held operands of the native construction seam, with meaning fixed below but no wire or Doc representation selected (`pre:keydeclare:evidence`), (`gate:ddeclare:seams`). The initial producer accepts only the selected production version; this restriction on its requests does not change recognition of other contract-accepted patches (`conv:ddeclare:selection`).

**Table (Request fields and operand types)** · `tab:dconstruct:request`

|Field or operand|Type and extent|
|----------------|---------------|
|context|&RequestedContext from (`def:drecognize:basis`)|
|word|DeclarationWord, exactly [u8;32]|
|version|FamilyVersion, initially [0,0,0]|
|placement|AtIssuance(&IssuanceIntent) or OnPath { token: NativeAsset, issuance: TransactionId, spend: OutputSubject, destination: &NativeSpendIntent }|
|funding|FundingIntent { inputs: &[OutputSubject], fee_asset: NativeAsset, maximum_fee: &UnsignedMagnitude, change: &[ChangeIntent] }|
|limits|LocalCeilings, with the same five dimensions and units as (`def:oborder:limits`)|
|UnsignedMagnitude|Borrowed nonnegative big-endian magnitude bytes; leading zero octets insignificant, zero allowed, no fixed-width narrowing or native encoding claim|
|ChangeIntent|asset: NativeAsset; destination: &NativeSpendIntent|
|NativeSpendIntent|Intended native spend condition, with public descriptor association; concrete carrier held|
|IssuanceIntent|Intended initial single-unit token issuance, including its ordinary issuing input, public issuance operands and destination; concrete constructor and carrier held|

**Rule (No hidden input selection)** · `rule:dconstruct:inputs` The request names the candidate funding outputs and permitted change destinations. Reject duplicate outpoints, conflicting roles or an unapproved output or fee rather than silently select replacement funds. The token input in OnPath is retained separately from ordinary fee funding; the native constructor accounts for every input and output exactly, returning all required change only to the named destinations (`rule:keydeclare:prepare`), (`inv:composition:exact-amounts`). This initial interface chooses explicit candidates, not a coin-selection service; missing funds give named inability, and unsupported multi-asset or script cases wait on their constructor instead of borrowing another domain's signing authority (`proposal:keydeclare:purpose`).

**Definition (What each piece of evidence warrants)** · `def:dconstruct:evidence` Preparation checks the obligations in (`tab:dconstruct:evidence`) against the frozen requested context. Native reads supply evidence, not permission; the domain verifies it through the existing witness and chain interfaces (`sig:oevidence:reads`), (`sig:chainnode:ports`). A consumer's selected word supplies intent only, and the declaration constructor neither opens a key document nor derives its name (`rule:keydeclare:production`).

**Table (Preparation obligations)** · `tab:dconstruct:evidence`

|Obligation|Source and check|
|----------|----------------|
|Chain and active rules|Requested genesis/configuration and admitted native context; correspondence to the selected branch|
|Input identity and amounts|Opened input-producer transactions, output views and required openings; exact assets and values|
|Spend availability|Complete native spend/branch evidence at the preparation basis; no inference from an empty lookup or stale cache|
|Token placement|CheckedPath and issuance/isolation account for OnPath; admitted initial issuance construction for AtIssuance|
|All affected token paths|Complete native inputs and outputs, with settlement where needed; no caller-named asset selector for the declaration|
|Signing permission|Admitted Declaration bindings obtained through composition, matched to actual private input conditions; no inferred key role|
|Fees, change and native validity|Complete native preparation, exact balance and permitted destinations, fee ceiling and admitted script/transaction checks|
|Declaration bytes|Canonical output under (`rule:keydeclare:production`); exact word and selected version|

**Algorithm (Freeze after checking, not before evidence)** · `alg:dconstruct:prepare` Validate request shape and version, reserve its bounds, obtain the named native evidence and check every obligation in (`def:dconstruct:evidence`). Then freeze the whole native preparation with its exact request, branch basis, input roles, output list, fee, declaration position and public binding associations. ReadyPreparation has a private constructor reached only here; a supplied CheckedPath or opaque native object must be checked for the same subject and basis, and a fixture assumption cannot create ReadyPreparation (`inv:oraclegraph:evidence`), (`pre:keydeclare:evidence`). Any mutation of the intended transaction discards readiness and requires preparation again before signing (`rule:keydeclare:signing-result`).

**Open Question (Carrier construction and its warrant)** · `open:dconstruct:carrier` The declaration construction owner must supply and admit the native initial single-unit issuance and supported token-movement constructors, with their full input/output and path checks, before ReadyPreparation can be produced. The chain's development-asset issuance and replenishment mechanism is a different subject and is not borrowed as proof of this token constructor (`rule:oraclelaw:token`), (`constr:chainsupply:token`), (`pre:keydeclare:evidence`). Its actual scripts, issuance layout and transaction validity evidence remain outside this design's cut; constructor absence yields Unable(CarrierNotAdmitted), not a fabricated checked preparation. The shared-foundation owners separately admit the native representation (`gate:chaindesign:native-types`). The carrier's construction concept is (`proposal:tokenmake:concept`).

**Construction (The domain's signing request)** · `constr:dconstruct:signing` DeclarationPurpose is a closed sum with the single variant Declaration. DeclarationSigningRequest borrows the immutable ReadyPreparation, its invocation-local attempt reference, the input index being signed, the admitted Declaration binding handle and a SchemePreparedMessage derived from that exact preparation. Only the domain preparation path constructs this request; public callers supply neither the message nor an arbitrary descriptor selector (`sig:keydeclare:signing`), (`proposal:keydeclare:purpose`). Multiple private inputs have distinct correlated requests whose signatures all return to the same frozen transaction. No key, key-document tweak or private material crosses into the domain (`rule:keydeclare:signing-result`).

**Gate (The message's bytes wait for its scheme)** · `gate:dconstruct:message` SchemePreparedMessage is a nominal held operand, not an arbitrary byte slice and not a selected 32-byte digest. The concrete binding must determine its derivation, length, native coverage and verifier before this type can have a production constructor. This design pins its provenance from ReadyPreparation and its correlation, but chooses no hash, sighash mode, script, signature encoding or wallet key role (`open:keydeclare:signing`), (`sig:keydeclare:signing`). The chain's Block, Faucet and Issuance message widths cannot supply those choices by analogy (`sig:chainmatch:wallet`).

**Open Question (The three-party signing agreement)** · `open:dconstruct:binding` The declaration domain, the wallet's holder and the consumer's cryptographic owners must agree the concrete Declaration binding and its coverage, verification and retirement contract. The consumer's records design a token-control signature under the asking domain's descriptor but admit no binding (`[PEERNETWORK-amend:crypto:token-control-custody]`), (`[PEERNETWORK-amend:observe:receipt-initializer]`). This holds scheme-specific design and production signing; custody remains the wallet holder's and cryptographic admission remains the consumer's. The Declaration boundary itself is used here as (`conv:ddeclare:selection`) states, not reopened by the missing binding.

**Algorithm (Verify, complete and submit the same attempt)** · `alg:dconstruct:complete` Obtain signatures through composition, match each completion to its attempt, input and admitted binding, and verify it against the prepared message before attaching it. Only a fully verified native transaction becomes Constructed, carrying its exact bytes and native TransactionId. Submit those bytes through the separate elements-operations write capability of (`sig:chainnode:ports`), never through ChainReads (`rule:keydeclare:signing-result`), (`postc:keydeclare:construction`), (`rule:keydeclare:submission`). A later observation may establish inclusion at its own basis; it does not retroactively turn preparation into inclusion or a declaration into an Authority verdict (`cor:keydeclare:window`).

**Judgment (Construction results)** · `judg:dconstruct:outcomes` DeclarationAnswer retains the request, attempt reference when allocated, actual usage and exactly one outcome from (`tab:dconstruct:outcomes`). Reasons are bounded domain enums, with a named native subject or held seam where applicable, not daemon diagnostics. Malformed caller intent is refused; missing evidence or a held capability is inability. Neither can replace an already uncertain signing or submission result (`judg:keydeclare:outcomes`), (`inv:composition:missing`).

**Table (Outcome sum)** · `tab:dconstruct:outcomes`

|Variant|Payload and meaning|
|-------|-------------------|
|Refused|BadVersion, ConflictingInputs, InvalidIntent or PolicyMismatch; request and failed field/role|
|Unable|EvidenceNeed, CarrierNotAdmitted, NativeRepresentationNotAdmitted, BindingNotAdmitted, CapabilityUnavailable or AllowanceSpent; subject/seam/dimension|
|Prepared|Borrowed ReadyPreparation; no completed signature or native submission claim|
|SigningUnresolved|Attempt and input correlation; possible signature escape, no inferred retirement|
|Constructed|Frozen transaction bytes, TransactionId and preparation basis; no submission claim|
|SubmissionAccepted|Same attempt and TransactionId, node response basis; no inclusion claim|
|SubmissionRejected|Same attempt and TransactionId, bounded established rejection for this submission; no proof about earlier calls|
|SubmissionUnknown|Same attempt and TransactionId with retained exact bytes where available; effect not established|

**Protocol (Outstanding work is not cancelled by forgetting it)** · `proto:dconstruct:uncertainty` Keep one live attempt reference through preparation, signing and submission; input reservations exclude conflicting reuse while known work is unresolved. A changed branch or intent prevents new signing until rechecking, but cannot revoke an escaped signature. Composition owns polling and cancellation and must return the actual classified completion or retain uncertainty; unknown signing retirement stays SigningUnresolved until the admitted binding contract settles it (`open:dconstruct:binding`). After a submission timeout, retain the exact bytes for an identical retry or query their native identity; lookup absence does not settle the earlier write. No disjoint replacement is authorized by uncertainty (`rule:keydeclare:submission`), (`alg:chainnode:exchange`), (`inv:composition:missing`). This design creates no durable request ledger or cross-process exclusive-spend guarantee.

**Algorithm (Bound the attempt before work)** · `alg:dconstruct:bounds` Charge input and retained intent bytes, evidence acquisition, native preparation, each signing exchange and submission against the caller's limits using (`def:oborder:units`) and (`alg:oborder:charge`). Before each allocation or native call reserve its proved conservative byte/work bound; the constructor and binding integrations must supply those bounds before enablement. Exact fee and balance arithmetic never rounds into the limit (`inv:composition:exact-amounts`). Exhaustion before effects yields Unable with its dimension; exhaustion or cancellation after effects may have escaped preserves the corresponding unresolved outcome instead of asserting no effect (`judg:dconstruct:outcomes`).

**Verification (The attempted effect stays the same)** · `verif:dconstruct:cases` Check that an absent carrier or signing admission cannot produce Prepared, that a changed output or fee invalidates preparation, and that a signature for another input or attempt cannot complete it. Contrast a known rejected submission with a lost reply and with an empty subsequent lookup. Check exact fee arithmetic above a machine-word width and refusal of repeated funding outpoints. These cases test the interface's distinctions and preservation of (`inv:composition:missing`) and (`inv:composition:exact-amounts`); native acceptance and signing coverage require the separately held real constructors and bindings, not a mock's success (`gate:ddeclare:seams`), (`gate:dconstruct:message`).
