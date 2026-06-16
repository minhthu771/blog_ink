#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, Map, Symbol};

const AUTHORS: &str = "authors";
const CONTENTS: &str = "contents";
const TOTALS: &str = "totals";
const TIP_COUNTS: &str = "tip_counts";
const WITHDRAWN: &str = "withdrawn";
const MESSAGES: &str = "messages";

/// `BlogInk` is a paid blog-tipping contract: a reader leaves a tip on a
/// blog post; the post accumulates tips; the author can later withdraw the
/// recorded tips. The contract keeps a per-article ledger of total amount,
/// number of tips, message-hash history, and a one-shot withdrawal flag.
#[contract]
pub struct BlogInk;

#[contractimpl]
impl BlogInk {
    /// Register a new blog post under a unique `post_id` and a `content_hash`
    /// pointer. The caller (the `author`) must authorize the transaction; the
    /// address is recorded as the post's owner and the per-post ledger is
    /// initialized to zero. Panics if the `post_id` already exists.
    pub fn publish_post(
        env: Env,
        author: Address,
        post_id: Symbol,
        content_hash: Symbol,
    ) {
        author.require_auth();

        let mut authors: Map<Symbol, Address> = env
            .storage()
            .instance()
            .get(&AUTHORS)
            .unwrap_or(Map::new(&env));
        if authors.contains_key(post_id.clone()) {
            panic!("post already exists");
        }

        let mut totals: Map<Symbol, u32> = env
            .storage()
            .instance()
            .get(&TOTALS)
            .unwrap_or(Map::new(&env));
        let mut tip_counts: Map<Symbol, u32> = env
            .storage()
            .instance()
            .get(&TIP_COUNTS)
            .unwrap_or(Map::new(&env));
        let mut withdrawn: Map<Symbol, bool> = env
            .storage()
            .instance()
            .get(&WITHDRAWN)
            .unwrap_or(Map::new(&env));
        let mut contents: Map<Symbol, Symbol> = env
            .storage()
            .instance()
            .get(&CONTENTS)
            .unwrap_or(Map::new(&env));

        authors.set(post_id.clone(), author);
        contents.set(post_id.clone(), content_hash);
        totals.set(post_id.clone(), 0u32);
        tip_counts.set(post_id.clone(), 0u32);
        withdrawn.set(post_id.clone(), false);

        env.storage().instance().set(&AUTHORS, &authors);
        env.storage().instance().set(&CONTENTS, &contents);
        env.storage().instance().set(&TOTALS, &totals);
        env.storage().instance().set(&TIP_COUNTS, &tip_counts);
        env.storage().instance().set(&WITHDRAWN, &withdrawn);
    }

    /// Tip a post. The `reader` authorizes the call, `amount` is added to
    /// the post's running total, the tip count is incremented, and a
    /// `message_hash` is recorded at the new tip index. Panics if the
    /// post does not exist, `amount` is zero, or the totals overflow.
    pub fn tip_post(
        env: Env,
        reader: Address,
        post_id: Symbol,
        amount: u32,
        message_hash: Symbol,
    ) {
        reader.require_auth();

        if amount == 0 {
            panic!("amount must be positive");
        }

        let authors: Map<Symbol, Address> = env
            .storage()
            .instance()
            .get(&AUTHORS)
            .unwrap_or(Map::new(&env));
        if !authors.contains_key(post_id.clone()) {
            panic!("post not found");
        }

        let mut totals: Map<Symbol, u32> = env
            .storage()
            .instance()
            .get(&TOTALS)
            .unwrap_or(Map::new(&env));
        let mut tip_counts: Map<Symbol, u32> = env
            .storage()
            .instance()
            .get(&TIP_COUNTS)
            .unwrap_or(Map::new(&env));
        let mut messages: Map<Symbol, Map<u32, Symbol>> = env
            .storage()
            .instance()
            .get(&MESSAGES)
            .unwrap_or(Map::new(&env));

        let current_total = totals.get(post_id.clone()).unwrap_or(0u32);
        let new_total = current_total
            .checked_add(amount)
            .expect("tip total overflow");
        totals.set(post_id.clone(), new_total);

        let current_count = tip_counts.get(post_id.clone()).unwrap_or(0u32);
        let new_count = current_count.checked_add(1u32).expect("tip count overflow");
        tip_counts.set(post_id.clone(), new_count);

        let mut post_messages: Map<u32, Symbol> = messages
            .get(post_id.clone())
            .unwrap_or(Map::new(&env));
        post_messages.set(new_count, message_hash);
        messages.set(post_id.clone(), post_messages);

        env.storage().instance().set(&TOTALS, &totals);
        env.storage().instance().set(&TIP_COUNTS, &tip_counts);
        env.storage().instance().set(&MESSAGES, &messages);
    }

    /// Authorize as the post's `author` and withdraw the post's accumulated
    /// tips. Marks the post as withdrawn so a second call panics. Returns
    /// the amount that was paid out. No real XLM transfer is performed —
    /// this is a ledger-only dApp for the bootcamp milestone.
    pub fn withdraw_tips(env: Env, author: Address, post_id: Symbol) -> u32 {
        author.require_auth();

        let authors: Map<Symbol, Address> = env
            .storage()
            .instance()
            .get(&AUTHORS)
            .unwrap_or(Map::new(&env));
        match authors.get(post_id.clone()) {
            Some(stored) => {
                if stored != author {
                    panic!("caller is not the post author");
                }
            }
            None => panic!("post not found"),
        }

        let mut withdrawn_map: Map<Symbol, bool> = env
            .storage()
            .instance()
            .get(&WITHDRAWN)
            .unwrap_or(Map::new(&env));
        if withdrawn_map.get(post_id.clone()).unwrap_or(false) {
            panic!("tips already withdrawn");
        }

        let totals: Map<Symbol, u32> = env
            .storage()
            .instance()
            .get(&TOTALS)
            .unwrap_or(Map::new(&env));
        let amount = totals.get(post_id.clone()).unwrap_or(0u32);

        withdrawn_map.set(post_id.clone(), true);
        env.storage().instance().set(&WITHDRAWN, &withdrawn_map);

        amount
    }

    /// Return the total accumulated tip amount for a post. Returns `0` if
    /// the post has not received any tips or does not exist.
    pub fn get_post_total(env: Env, post_id: Symbol) -> u32 {
        let totals: Map<Symbol, u32> = env
            .storage()
            .instance()
            .get(&TOTALS)
            .unwrap_or(Map::new(&env));
        totals.get(post_id).unwrap_or(0u32)
    }

    /// Return the number of individual tips recorded against a post.
    /// Returns `0` if the post has not been tipped or does not exist.
    pub fn get_tip_count(env: Env, post_id: Symbol) -> u32 {
        let tip_counts: Map<Symbol, u32> = env
            .storage()
            .instance()
            .get(&TIP_COUNTS)
            .unwrap_or(Map::new(&env));
        tip_counts.get(post_id).unwrap_or(0u32)
    }

    /// Return the author address recorded for a given post. Panics if the
    /// post has not been published.
    pub fn get_author(env: Env, post_id: Symbol) -> Address {
        let authors: Map<Symbol, Address> = env
            .storage()
            .instance()
            .get(&AUTHORS)
            .unwrap_or(Map::new(&env));
        authors.get(post_id).expect("post not found")
    }
}
