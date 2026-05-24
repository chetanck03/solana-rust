# Solana Counter Program

A simple Solana smart contract (program) that maintains a counter. You can increase or decrease the counter value.

---

## What This Contract Does

1. **Counter Account** — Ek account hai jisme ek number (count) stored hai on-chain.
2. **Increase / Decrease** — Client side se instruction bhejte ho ki counter badhao ya ghatao.
3. **Signer Check** — Contract check karta hai ki jo account bhej raha hai, usne transaction sign kiya hai ya nahi (security ke liye).

---

## How It Works (Simple Flow)

```
Client (JS/TS) ---> Transaction (with instruction: Increase/Decrease)
                        |
                        v
              Solana Program (lib.rs)
                        |
                        v
              1. Check signer ✅
              2. Read counter data from account
              3. Increase or Decrease count
              4. Write updated data back to account
```

---

## Project Structure

```
solana-part1/
├── Cargo.toml          # Dependencies (solana-program, borsh)
├── src/
│   └── lib.rs          # Main contract code
└── README.md
```

---

## Setup Commands

```bash
# 1. Create a new Rust library project
cargo init --lib

# 2. Add Solana program dependency
cargo add solana-program

# 3. Add Borsh (for serialization/deserialization)
cargo add borsh
```

---

## Build & Deploy Commands

```bash
# Build the program for Solana (BPF target)
cargo build-sbf

# Start local Solana validator (for testing)
solana-test-validator

# Set CLI to localhost
solana config set --url localhost

# Deploy the program
solana program deploy ./target/deploy/solana.so

# Check your wallet balance
solana balance
```

---

## Key Concepts

| Concept | Explanation |
|---------|-------------|
| **Program** | Solana me smart contract ko "program" bolte hain. Ye on-chain deploy hota hai. |
| **Account** | Solana me sab kuch accounts me store hota hai — data bhi, SOL bhi. |
| **Instruction** | Client se program ko batate ho ki kya karna hai (Increase ya Decrease). |
| **Borsh** | Serialization format — Rust struct ko bytes me convert karta hai taaki on-chain store ho sake. |
| **Entrypoint** | Program ka main function — jab koi transaction aata hai, yahi function call hota hai. |
| **Signer** | Jo account transaction sign karta hai, wahi authorized hai changes karne ke liye. |

---

## Dependencies

| Crate | Purpose |
|-------|---------|
| `solana-program` | Solana program SDK — accounts, entrypoint, errors sab isme hai |
| `borsh` | Binary serialization — struct ko bytes me convert karne ke liye |

---

## Notes

- Ye program **Solana devnet/localnet** pe deploy hota hai, mainnet pe test mat karo bina soche.
- `cargo build-sbf` use karo build ke liye (normal `cargo build` se Solana binary nahi banti).
- Counter ki initial value 0 honi chahiye jab account create karo client side se.
