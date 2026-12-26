// SPDX-License-Identifier: GPL-3.0-or-later
//! Linux loopback integration tests. See README.md for disposable lab prerequisites.
#![cfg(target_os = "linux")]
use lab::Lab;
use process::Node;
use serde_json::{Value as V, json};
use std::{
	fs,
	io::{Read, Write},
	os::unix::{ffi::OsStrExt, fs::symlink},
	path::{Path, PathBuf},
	process::{Child, Command, Stdio},
	time::{Duration, Instant, UNIX_EPOCH},
};

mod central;
mod identities;
mod lab;
mod postgres;
mod process;
mod server;
mod transport;

const BIN: &str = env!("CARGO_BIN_EXE_janusd");
const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const DEF: &str = "client/definitions";
const RUNS: &str = "client/runs";
const HOST: &str = "client/hosts/one";
const REPOS: &str = "client/hosts/one/repositories";
mod helpers;
use helpers::*;
mod acme;
mod actions;
mod adapters;
mod admission;
mod backup;
mod bootstrap;
mod bootstrap_dialog;
mod bootstrap_owner;
mod browser;
mod catalog;
mod completed;
mod control;
mod crossing;
mod detection;
mod discovery;
mod encrypted;
mod estimate;
mod existing;
mod expiry;
mod foundation;
mod hive;
mod host;
mod indexer;
mod innodb;
mod interval;
mod links;
mod maintenance;
mod managed;
mod members;
mod monitor;
mod pins;
mod policy;
mod profiles;
mod push;
mod reload;
mod restored;
mod retention;
mod runner;
mod safety;
mod scale;
mod schedules;
mod shrink;
