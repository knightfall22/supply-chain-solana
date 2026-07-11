# Solana-Based Supply Chain Protocol

## Introduction
This project focuses on the implementation and deployment of a supply chain protocol on a public blockchain. By leveraging a public blockchain environment, the protocol aims to improve upon existing frameworks by eliminating the need for stakeholders to manage low-level blockchain operations while significantly enhancing system traceability and auditability. Furthermore, this architecture strengthens product provenance by integrating verification and identity data directly on-chain. 

To implement this protocol, Solana was chosen over other blockchain environments (like Ethereum) because it has significantly lower average network latency and much higher average transaction throughput. Additionally, Solana’s transaction costs are orders of magnitude lower. 

Solana uses a read-write aware parallel execution engine. While this execution strategy provides the aforementioned benefits, it presents potential issues like dense dependency and write-write conflict dominance, which could negatively affect the success rate of transactions on congested networks. To mitigate this inherent architectural constraint, the proposed supply chain protocol is explicitly designed around isolated state fragmentation. By allocating distinct, localized accounts for each Product and Escrow Contract, the protocol ensures that concurrent logistics updates do not converge on a single global state, thereby maximizing the network's capacity for parallel execution.

## Architecture

![Architecture](assets/architecture_sol.png)

The system design illustrates the progression of a physical asset from inception to lifecycle termination across several transactional phases:

* **Product Inception and Provenance**: The execution sequence begins with the Organization (Org) invoking the program to initialize a new asset via the `Create Product` instruction. This instantiates a dedicated on-chain Product account containing product metadata that helps provide provenance.
* **Independent Quality and Compliance Verification**: Once the product state is live, a compliance check is initiated. The organization triggers a Request Authorization flow directed at an independent Verification Authority (VA). Upon passing validation rules, the VA signs and executes the Issue Authorization instruction, appending immutable verification metadata (represented as an NFT) directly to the Product's state.
* **Financial Escrow and Agreement Bonding**: The Org establishes a financial commitment for transit by executing `Propose Contract`. The proposed contract serves as an agreement between a proposing organization and a logistics organization. This instantiates an autonomous Contract account (Vault) on-chain. This escrow contract holds the payment tokens securely, mapping the financial terms of delivery to the physical transit details.
* **Transit and Chain of Custody**: As the physical product moves through the supply chain, its digital ownership is transferred across multiple Logistics accounts. Because Logistics acts as an abstraction containing multiple accounts, this step-by-step transfer creates a highly verifiable, immutable chain of custody. A logistics organization has to accept a proposed contract before the transfer custody lifecycle can begin.
* **Retail Handoff**: Once the product reaches its final destination, the last Logistics node transfers ownership to the Retailer. The Retailer represents the end state of the product's supply chain lifecycle. Upon receiving the product, the Retailer automatically triggers the termination of the Contract. Terminating the contract executes the final automated logic, which releases the escrowed payment directly to the Logistics entity that fulfilled the delivery.

## Results
We evaluated the costs associated with executing the protocol’s core stakeholder actions. Measurements were extracted from the network’s (localnet and devnet) transaction logs. The Solana network charges a baseline execution fee (typically 5,000 lamports per signature) to process a transaction. Operations that allocate new on-chain state require an additional rent-exemption deposit, whereas actions that merely modify existing state incur only the minimal network execution fee.

The most expensive action is `Create Product`, which costs 7,465,800 lamports (~0.008 SOL). In contrast, operational movement like transferring custody or accepting contracts is practically free (10,000 lamports).

To gain a deeper understanding of how these values interplay within a real system, we mapped out a standard happy path lifecycle for a single product:
1. **Inception**: The Organization creates the product on-chain (`Create Product`: 7,465,800 lamports).
2. **Verification**: A Verification Authority attests to the product (`Verify product`: 3,185,400 lamports).
3. **Logistics Hand-off**: The Organization creates an escrow agreement (`Propose contract`: 1,689,320 lamports) and Logistics accepts it (`Accept contract`: 10,000 lamports).
4. **Transit**: Physical custody changes hands, perhaps twice—once to the main carrier, once to the last-mile delivery (`Transfer product custody`: 10,000 × 2 = 20,000 lamports).
5. **End of Line**: The Retailer receives the product and marks the journey complete (`Terminate lifecycle`: 1,694,320 lamports).

**The total lifecycle cost for this simple example is ~14,064,840 Lamports (0.01406 SOL).**

As demonstrated, the bulk of the financial friction is entirely front-loaded at state creation. After a product has been onboarded, operational movement across the system becomes virtually cost-free. Ergo, the system highly rewards high-transit, complex supply chains once the initial deposit is paid. To further optimize the protocol, a rent recovery mechanism is implemented to return the rent to the participant upon contract rejection or lifecycle termination.

---

> **Note**: This project is currently a work in progress.
