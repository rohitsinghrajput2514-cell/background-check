# 🔐 Background Check Privacy Contract

A privacy-first smart contract built using Soroban on the Stellar blockchain to securely record and verify background check results without exposing sensitive data.

---

## 📌 Project Description

This project leverages **Soroban smart contracts** to provide a secure and tamper-proof way to store the outcome of background checks while preserving user privacy.

Instead of storing confidential information such as personal records or verification details directly on-chain, this contract records only:

* A **status** (pass/fail)
* A **cryptographic hash** of the result
* A **timestamp**

This ensures that sensitive data remains off-chain, while still enabling trustless verification.

---

## ⚙️ What It Does

The contract enables:

* 🧾 **Recording Results**
  Authorized entities (admin) can store the outcome of a background check.

* 🔍 **Verification**
  Anyone can verify whether a background check exists for a given user.

* 🔐 **Privacy Preservation**
  Only hashed data is stored, preventing exposure of sensitive information.

* ⛓️ **Tamper-Proof Records**
  Once written, records cannot be altered due to blockchain immutability.

---

## ✨ Features

### 🔒 Privacy-Focused Design

* No raw personal or sensitive data stored on-chain
* Uses cryptographic hashes for secure verification

### 👤 User-Based Records

* Each record is tied to a unique user identifier
* Supports scalable identity mapping

### 🧑‍⚖️ Admin-Controlled Writes

* Only authorized admin can store results
* Prevents unauthorized or malicious entries

### ⏱️ Timestamped Entries

* Each record includes a ledger timestamp
* Enables audit trails and record tracking

### ⚡ Lightweight & Efficient

* Minimal storage usage
* Optimized for low transaction costs on Stellar

---

## 🏗️ Contract Structure

### 📦 Data Model

```rust
Record {
    status: u32,          // 0 = fail, 1 = pass
    result_hash: BytesN<32>,
    timestamp: u64,
}
```

### 🗂️ Storage Keys

* `Admin` → Stores contract administrator
* `Result(user)` → Stores background check record for a user

---

## 🔑 Core Functions

| Function       | Description                                 |
| -------------- | ------------------------------------------- |
| `init(admin)`  | Initializes contract with admin             |
| `set_result()` | Stores background check result (admin only) |
| `get_result()` | Retrieves stored record                     |
| `has_result()` | Checks if a record exists                   |
| `get_admin()`  | Returns admin address                       |

---

## 🚀 Use Cases

* 🏢 Employment verification
* 🏠 Tenant screening
* 💳 Financial compliance (KYC/AML)
* 🪪 Identity verification systems
* 🎓 Academic credential validation

---

## 🛠 Tech Stack

* **Rust**
* **Soroban SDK**
* **Stellar Blockchain**

---

## 🔧 Setup & Usage

### 1️⃣ Build Contract

```bash
stellar contract build
```

### 2️⃣ Deploy Contract

```bash
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/your_contract.wasm
```

### 3️⃣ Initialize

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  -- init \
  --admin <ADMIN_ADDRESS>
```

### 4️⃣ Store Result

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  -- set_result \
  --user <USER_ID_HASH> \
  --status 1 \
  --result_hash <HASH>
```

---

## 🔮 Future Improvements

* 🔐 Multi-admin or role-based access control
* ⏳ Expiry/validity period for background checks
* 🧠 Zero-Knowledge Proof integration for advanced privacy
* 📊 Multi-status system (e.g., flagged, under review)
* 🌐 Frontend dashboard for interaction

---

## 📄 License

MIT License

---

## 🤝 Contributing

Contributions are welcome! Feel free to open issues or submit pull requests to improve the contract.

---

## 💡 Summary

This project demonstrates how blockchain can be used responsibly—ensuring **trust and verification without sacrificing privacy**. It’s a simple yet powerful foundation for building secure identity and compliance systems on Stellar.




wallet address: GBU7YXDGNFWX3CVOATPXQVU6XCKGSHLVAXO2WMMRSOLPGCNINJS6D2XP 

contract address: CC4D6V4WALWGIZLTAFJEHUKQOWSAB6RZH4MNOGLAGXUIBWDBKXPMCAXQ

https://stellar.expert/explorer/testnet/contract/CC4D6V4WALWGIZLTAFJEHUKQOWSAB6RZH4MNOGLAGXUIBWDBKXPMCAXQ

<img width="1915" height="1068" alt="image" src="https://github.com/user-attachments/assets/8323e4ef-0bd9-4ca9-abc7-cc0dcecc71ab" />
