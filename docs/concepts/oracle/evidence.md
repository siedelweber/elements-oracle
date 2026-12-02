# Native evidence used by the oracle · `reg:oracleevidence:sources`

## What the sources establish · `sec:oracleevidence:scope`

**Preamble (A narrow native evidence register)** · `pref:oracleevidence:scope` This register owns the native naming, reduction and leaf-size facts used by evaluation. Shared issuance and chain-validity facts retain their homes in the chain's evidence register (`reg:chainevidence:sources`). Source inspection establishes neither the state of a running deployment nor realization of the covenant premise (`cav:practice:repository-boundary`).

**Fact (Native naming inputs)** · `fact:oracleevidence:names` A transaction's native identifier hashes its base serialization. A header's native name hashes the configured header form and excludes the block proof's witness. These name preimages have no oracle envelope (`tab:oracleevidence:locations`).

**Fact (Transaction base fields)** · `fact:oracleevidence:base` The base serialization retains version, input and output vectors, issuance fields and locktime, but no witness payload. Its vector framing is finite, and each ordinary input names its parent outpoint (`tab:oracleevidence:locations`).

**Fact (Leaf and internal preimage sizes)** · `fact:oracleevidence:leaf-size` A valid base has nonempty inputs and outputs, a minimum 41-byte ordinary input and a minimum 44-byte non-null asset/value output, with 11 further bytes of minimum framing. A base-tree internal preimage is two 32-byte hashes (`tab:oracleevidence:locations`). The resulting separation is used by (`pf:oraclegraph:leaf-domain`).

## Source locations · `sec:oracleevidence:locations`

**Explanation (Source identity and locators)** · `expl:oracleevidence:source` The locators in the table are relative to Elements commit 21e8aea70d62a3ec1d48cd84e837d175985aec93. Each first cell cites the fact supported by those opened source locations; the commit alone fixes the inspected source (`pref:oracleevidence:scope`).

**Table (Opened source locations)** · `tab:oracleevidence:locations`

|Fact|Source locations|
|----|----------------|
|(`fact:oracleevidence:names`)|src/primitives/transaction.cpp:80–101; src/primitives/block.cpp:24–54|
|(`fact:oracleevidence:base`)|src/primitives/transaction.h:29–60,163–240,276–304,447–476|
|(`fact:oracleevidence:leaf-size`)|src/primitives/transaction.h:29–60,163–240,276–304,447–476; src/primitives/confidential.h:16–64,100–164; src/consensus/tx_check.cpp:14–17; src/consensus/merkle.cpp:45–74|
