// SPDX-License-Identifier: GPL-3.0-or-later
//! Isolated in-memory fixtures for legacy configuration API contracts.
use async_trait::async_trait;
use janusd::janus_kv::{BatchOp, Error, Key, KvEntry, KvStore, Value};
use std::{collections::BTreeMap, sync::Mutex};

#[allow(dead_code)]
pub fn key(parts: &[&str]) -> Key {
	Key::from_parts(parts).expect("valid key")
}
pub fn store(_: &str) -> Memory {
	Memory::default()
}

#[derive(Default)]
pub struct Memory(Mutex<BTreeMap<Key, Value>>);
#[async_trait]
impl KvStore for Memory {
	async fn get(&self, key: &Key) -> Result<Option<Value>, Error> {
		Ok(self.0.lock().unwrap().get(key).cloned())
	}
	async fn put(&self, key: Key, value: Value) -> Result<(), Error> {
		self.0.lock().unwrap().insert(key, value);
		Ok(())
	}
	async fn delete(&self, key: &Key) -> Result<bool, Error> {
		Ok(self.0.lock().unwrap().remove(key).is_some())
	}
	async fn exists(&self, key: &Key) -> Result<bool, Error> {
		Ok(self.0.lock().unwrap().contains_key(key))
	}
	async fn scan(&self, prefix: &Key, after: Option<&Key>, limit: u32) -> Result<Vec<KvEntry>, Error> {
		Ok(self
			.0
			.lock()
			.unwrap()
			.range(prefix.clone()..)
			.take_while(|(k, _)| k.as_slice().starts_with(prefix.as_slice()))
			.filter(|(k, _)| after.is_none_or(|a| *k > a))
			.take(limit as usize)
			.map(|(k, v)| KvEntry {
				key: k.clone(),
				value: v.clone(),
			})
			.collect())
	}
	async fn write_batch(&self, ops: Vec<BatchOp>) -> Result<(), Error> {
		let mut rows = self.0.lock().unwrap();
		for op in ops {
			match op {
				BatchOp::Put { key, value } => {
					rows.insert(key, value);
				}
				BatchOp::Delete { key } => {
					rows.remove(&key);
				}
			}
		}
		Ok(())
	}
}
