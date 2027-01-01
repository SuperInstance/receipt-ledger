//! Process-lifetime intern for runtime-built labels.
//!
//! [`crate::Receipt::actor`] and [`crate::Receipt::action_kind`] stay
//! `&'static str`, the published field types. A label that is not already
//! `'static` is copied once into process-lifetime storage and reused for
//! every later equal string. The published `Receipt::new` path does not
//! intern: it stores the caller's `'static` labels unchanged.
//!
//! Interned bytes live until the process ends. That is the cost of keeping
//! the published field types. This module does not free them.

use std::collections::BTreeMap;
use std::sync::Mutex;

static POOL: Mutex<BTreeMap<String, &'static str>> = Mutex::new(BTreeMap::new());

/// Return a `'static` copy of `label`, leaking at most once per distinct
/// string for the life of the process.
pub fn intern_label(label: &str) -> &'static str {
    let mut pool = POOL.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(existing) = pool.get(label) {
        return existing;
    }
    let leaked: &'static str = Box::leak(label.to_string().into_boxed_str());
    pool.insert(label.to_string(), leaked);
    leaked
}
