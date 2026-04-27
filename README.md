# E-Voting on Solana

An on-chain e-voting smart contract built with the [Anchor Framework](https://www.anchor-lang.com/) on the Solana blockchain. Created as a Web3 / Solana development learning project.

## Features

- **Create election** — admin defines a title, description, start time, and end time
- **Add candidates** — admin adds candidates before the election starts (max 10)
- **Vote** — each wallet can only vote **once** per election, enforced on-chain via PDA
- **Close election** — admin can close the election early; the winner is automatically logged
- **Anti double-vote** — cryptographically prevented using PDA seeds `[vote, election, voter]`

## Stack

| Layer | Technology |
|---|---|
| Smart Contract | Rust + Anchor `0.32.1` |
| Runtime | Solana (localnet) |
| Tests | TypeScript + Mocha + Chai |
| Package Manager | Yarn |
| Rust Toolchain | `1.89.0` |

## Prerequisites

Make sure the following tools are installed:

```bash
# Solana CLI
sh -c "$(curl -sSfL https://release.solana.com/stable/install)"

# Anchor CLI
cargo install --git https://github.com/coral-xyz/anchor avm --locked
avm install 0.32.1 && avm use 0.32.1

# Node.js & Yarn
npm install -g yarn
```

## Installation

```bash
git clone <repo-url>
cd learn-solana
yarn install
```

## Running

```bash
# Build the smart contract
anchor build

# Run all tests (automatically spins up a localnet validator)
anchor test
```

Expected test output:

```
e-voting
  ✔ Creates a new election
  ✔ Admin adds candidates (before election starts)
  Waiting for election to start (5 seconds)...
  ✔ Voting: user casts a vote (6xxx ms)

3 passing
```

## On-Chain Architecture

### Accounts

#### `Election`
Stores the full election state, including the candidate list.

| Field | Type | Description |
|---|---|---|
| `admin` | `Pubkey` | Election owner |
| `title` | `String` | Title (max 50 chars) |
| `description` | `String` | Description (max 200 chars) |
| `start_time` | `i64` | Unix timestamp — voting opens |
| `end_time` | `i64` | Unix timestamp — voting closes |
| `is_active` | `bool` | Election status |
| `total_votes` | `u64` | Total votes cast |
| `candidates` | `Vec<CandidateData>` | Candidate list (max 10) |

#### `CandidateData` (embedded in Election)

| Field | Type | Description |
|---|---|---|
| `name` | `String` | Candidate name (max 50 chars) |
| `tagline` | `String` | Tagline (max 100 chars) |
| `vote_count` | `u64` | Number of votes received |

#### `VoteRecord` (PDA)
Proof that a voter has already voted. Derived from:
```
seeds = [b"vote", election.key(), voter.key()]
```
Because this is a unique PDA, a second vote attempt will fail when `init` tries to create an account that already exists.

| Field | Type | Description |
|---|---|---|
| `voter` | `Pubkey` | Voter's wallet |
| `election` | `Pubkey` | The election voted in |
| `candidate_index` | `u8` | Index of the chosen candidate |

### Instructions

```
create_election(title, description, start_time, end_time)
    └─ admin only (Signer), pays rent for the Election account

add_candidate(name, tagline)
    └─ admin only, must be called before start_time, max 10 candidates

vote(candidate_index)
    └─ anyone, only while start_time ≤ now ≤ end_time
    └─ inits a VoteRecord PDA → double-vote is impossible

close_election()
    └─ admin only, sets is_active = false, logs the winner
```

### Flow Diagram

```
Admin                        On-Chain                       Voter
  │                             │                              │
  ├─ create_election() ────────►│ Election account created     │
  │                             │                              │
  ├─ add_candidate() ──────────►│ candidates[] appended        │
  ├─ add_candidate() ──────────►│ (before start_time)          │
  │                             │                              │
  │               [start_time reached]                         │
  │                             │                              │
  │                             │◄──── vote(idx) ──────────────┤
  │                             │  VoteRecord PDA created      │
  │                             │  candidate.vote_count += 1   │
  │                             │                              │
  ├─ close_election() ─────────►│ is_active = false            │
  │                             │ winner logged                │
```

## Error Codes

| Code | Message |
|---|---|
| `TitleTooLong` | Title exceeds 50 characters |
| `DescriptionTooLong` | Description exceeds 200 characters |
| `InvalidTimeRange` | `start_time` must be less than `end_time` |
| `NameTooLong` | Candidate name exceeds 50 characters |
| `TaglineTooLong` | Tagline exceeds 100 characters |
| `ElectionClosed` | Election has already been closed |
| `ElectionAlreadyStarted` | Cannot add candidates after voting has begun |
| `MaxCandidatesReached` | Maximum of 10 candidates reached |
| `ElectionNotStarted` | Election has not started yet |
| `ElectionEnded` | Voting period has ended |
| `InvalidCandidate` | Candidate index out of range |

## Anchor Concepts Covered

- `#[account(init)]` — allocate a new on-chain account
- `#[account(has_one = admin)]` — field-based access constraint
- **PDA (Program Derived Address)** — deterministic address for double-vote prevention
- `seeds` & `bump` — deriving a PDA from multiple seeds
- `Clock::get()` — reading on-chain time
- `#[error_code]` — custom errors with descriptive messages
- `msg!()` — on-chain logging
- **CPI (Cross-Program Invocation)** — foundation for integrating with other programs

## License

MIT
