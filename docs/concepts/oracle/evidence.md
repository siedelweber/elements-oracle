# Native evidence used by the oracle · `reg:oracleevidence:sources`

## What the sources establish · `sec:oracleevidence:scope`

**Preamble (A narrow native evidence register)** · `pref:oracleevidence:scope` This register owns the native naming, reduction and leaf-size facts used by evaluation and the source premises of the reading's amount-range argument. Shared issuance and chain-validity facts retain their homes in the chain's evidence register (`reg:chainevidence:sources`). Source inspection establishes neither the state of a running deployment nor realization of the covenant premise (`cav:practice:repository-boundary`).

**Fact (Native naming inputs)** · `fact:oracleevidence:names` A transaction's native transaction identifier hashes its base serialization; its witness transaction identifier hashes its full native serialization, including witnesses when present, and equals the transaction identifier when no witness is present. A header's native block hash hashes the configured committed header form and excludes the block proof's witness. It therefore does not identify a particular solution or signblock witness. These name preimages have no oracle envelope (`tab:oracleevidence:locations`).

**Fact (Transaction base fields)** · `fact:oracleevidence:base` The base serialization retains version, input and output vectors, issuance fields and locktime, but no witness payload. Its vector framing is finite, and each ordinary input names its parent outpoint (`tab:oracleevidence:locations`).

**Fact (Leaf and internal preimage sizes)** · `fact:oracleevidence:leaf-size` A valid base has nonempty inputs and outputs, a minimum 41-byte ordinary input and a minimum 44-byte non-null asset/value output, with 11 further bytes of minimum framing. A base-tree internal preimage is two 32-byte hashes (`tab:oracleevidence:locations`). The resulting separation is used by (`pf:oraclegraph:leaf-domain`).

**Fact (Source premises for the amount range)** · `fact:oracleevidence:amount-range` At the source selected by (`expl:oracleevidence:source`), block-header timestamps are unsigned 32-bit integers; median time takes the last eleven available headers; contextual header validation requires each non-genesis timestamp to exceed the predecessor's median. CheckBlock bounds non-witness serialized bytes times four by four million, so a validated non-genesis block has at most one million such bytes. An explicit Elements value occupies one prefix byte and eight big-endian value bytes, giving a conservative nonnegative amount bound of 2^64−1. The supplied genesis constructors create one output and, in their Elements variants, append at most one asset output and one reissuance-token output; genesis has a separate validation path and is not assumed to satisfy the ordinary block-size check (`tab:oracleevidence:locations`). These are six source premises for (`arg:oracleread:amount-range`), not evidence that an arbitrary deployment uses them. A different genesis construction or validation rule requires its own bound under (`req:oraclepremise:reliance`).

## Source locations · `sec:oracleevidence:locations`

**Explanation (Source identity and locators)** · `expl:oracleevidence:source` The locators in the table are relative to Elements commit 21e8aea70d62a3ec1d48cd84e837d175985aec93. Each first cell cites the fact supported by those opened source locations; the commit alone fixes the inspected source (`pref:oracleevidence:scope`).

**Table (Opened source locations)** · `tab:oracleevidence:locations`

|Fact|Source locations|
|----|----------------|
|(`fact:oracleevidence:names`)|src/primitives/transaction.cpp:80–101; src/primitives/block.cpp:24–54|
|(`fact:oracleevidence:base`)|src/primitives/transaction.h:29–60,163–240,276–304,447–476|
|(`fact:oracleevidence:leaf-size`)|src/primitives/transaction.h:29–60,163–240,276–304,447–476; src/primitives/confidential.h:16–64,100–164; src/consensus/tx_check.cpp:14–17; src/consensus/merkle.cpp:45–74|
|(`fact:oracleevidence:amount-range`), timestamp width|src/primitives/block.h:208–216; src/chain.h:190–196|
|(`fact:oracleevidence:amount-range`), median window|src/chain.h:353–377|
|(`fact:oracleevidence:amount-range`), strict next timestamp|src/validation.cpp:4825–4844,4957–4968,5000–5003|
|(`fact:oracleevidence:amount-range`), non-genesis size|src/validation.cpp:4588–4590; src/consensus/consensus.h:15–21|
|(`fact:oracleevidence:amount-range`), explicit value width|src/primitives/confidential.h:16–66,130–153|
|(`fact:oracleevidence:amount-range`), genesis outputs|src/kernel/chainparams.cpp:76–96,1209–1227,1837–1855; src/issuance.cpp:69–98; src/validation.cpp:2779–2794|
