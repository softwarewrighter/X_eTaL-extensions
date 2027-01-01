//! What the extension keeps between calls: specs being filled, runs
//! started, and runs finished and not yet freed. ABI V1 has no
//! handles, so each is named by an Int the extension gives out.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use xetal_ext_sdk::OwnedError;

use crate::engine::{Outcome, Running, Spec};

/// One table: handles to values.
pub struct Table<T> {
    next: i64,
    items: BTreeMap<i64, T>,
}

impl<T> Table<T> {
    const fn new() -> Self {
        Self {
            next: 1,
            items: BTreeMap::new(),
        }
    }

    /// Keeps a value and gives its handle.
    pub fn keep(&mut self, item: T) -> i64 {
        let handle = self.next;
        self.next += 1;
        self.items.insert(handle, item);
        handle
    }

    /// The value of a handle, or an error naming what kind was meant.
    pub fn at(&mut self, handle: i64, what: &str) -> Result<&mut T, OwnedError> {
        self.items
            .get_mut(&handle)
            .ok_or_else(|| no_handle(handle, what))
    }

    /// Takes a handle's value out.
    pub fn take(&mut self, handle: i64, what: &str) -> Result<T, OwnedError> {
        self.items
            .remove(&handle)
            .ok_or_else(|| no_handle(handle, what))
    }

    /// Puts a value under a handle given before.
    pub fn put(&mut self, handle: i64, item: T) {
        self.items.insert(handle, item);
    }

    /// How many values are kept.
    pub fn len(&self) -> usize {
        self.items.len()
    }
}

fn no_handle(handle: i64, what: &str) -> OwnedError {
    crate::args::bad("no-handle", format!("{handle} is not the handle of {what}"))
}

pub static SPECS: Mutex<Table<Spec>> = Mutex::new(Table::new());
pub static RUNS: Mutex<Table<Running>> = Mutex::new(Table::new());
pub static ENDED: Mutex<Table<Outcome>> = Mutex::new(Table::new());

/// A table, locked.
pub fn lock<T>(table: &'static Mutex<Table<T>>) -> MutexGuard<'static, Table<T>> {
    table.lock().unwrap_or_else(PoisonError::into_inner)
}
