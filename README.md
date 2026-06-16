# blog_ink

## Project Title
blog_ink

## Project Description
blog_ink is a Soroban smart contract that powers a paid blog-tipping
workflow on Stellar. Authors publish posts by registering a content hash,
readers tip the posts they enjoy, and the contract keeps a transparent
per-article ledger of who earned what. The MVP focuses on the single most
important on-chain action for a creator economy — paying a writer — and
stores everything authors need to track their earnings directly on-chain
without trusting a third-party platform.

## Project Vision
The long-term goal of blog_ink is to give independent writers a fair,
permissionless monetization rail that runs at the cost of a single Stellar
transaction. By keeping per-post ledgers on-chain, tips become auditable
by anyone, withdrawal logic cannot be censored by a platform, and authors
remain the sole owners of their audience relationship. Future iterations
will grow from a tip jar into a full creator-economy primitive: paid
comments, recurring support, and on-chain royalty splits between
co-authors.

## Key Features
- `publish_post`: the author registers a new post with a unique `post_id`
  and a `content_hash` pointer; the contract records the author as the
  post's owner.
- `tip_post`: a reader authorizes a tip of a chosen `amount` against a
  post and optionally attaches a `message_hash`; the post's total and tip
  count are incremented and a per-tip entry is stored in the ledger.
- `withdraw_tips`: the author of a post authorizes a one-time withdrawal
  of the post's accumulated tips; the contract marks the post as
  withdrawn so the action cannot be replayed.
- `get_post_total`, `get_tip_count`, `get_author`: read-only views that
  let any client (frontend, indexer, audit tool) inspect the per-post
  ledger without sending a transaction.
- Per-post authorization: every state-changing call uses
  `require_auth()` so only the author can publish or withdraw, and only
  the reader can sign their own tip.

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** content dApp — see `contracts/blog_ink/src/lib.rs` for the full blog_ink business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** `<CCGFG54K7R7X45YQ4BAFH4YPAFTSZ6VGFDA6OK25KVGSHKDE6TLFIYZL>`
- **Explorer template:** `https://stellar.expert/explorer/testnet/tx/385cf035850ed7c0894e1433a2e7538f73a960dbe64ae337b981ff8eb0b0eed6`
- **Screenshot of deployed contract on Stellar Expert:**
  `_(https://ibb.co/4gYC5kKS)_`


## Future Scope
- Replace the in-contract `u32` tip ledger with a real XLM (or USDC)
  transfer by integrating the Stellar asset contract, so `withdraw_tips`
  actually moves funds to the author.
- Add a per-author aggregate view (`get_author_earnings`) that sums the
  totals across every post the address has published.
- Support multiple co-authors per post with configurable royalty splits
  stored alongside the post metadata.
- Add recurring / subscription tips by storing a `tipper -> post`
  interval entry that the contract can charge on a schedule.
- Build a small web frontend (Freighter + Soroban RPC) that lets a
  reader paste a post id, choose an amount, and watch the on-chain
  totals update in real time.
- Write a full test suite under `contracts/blog_ink/src/test.rs` that
  exercises the happy path, double-publish, double-withdraw, and
  not-the-author rejection cases.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `blog_ink` (content)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
