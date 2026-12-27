// SPDX-License-Identifier: GPL-3.0-or-later
//! Souffle : interface et garde-fous autour du moteur Chromium de Windows (WebView2).
#![windows_subsystem = "windows"]
#[cfg_attr(not(windows), allow(dead_code))] mod adblock;
#[cfg_attr(not(windows), allow(dead_code))] mod anime;
#[cfg_attr(not(windows), allow(dead_code))] mod langue;
#[cfg_attr(not(windows), allow(dead_code))] mod maj;
#[cfg_attr(not(windows), allow(dead_code))] mod pages;
#[cfg_attr(not(windows), allow(dead_code))] mod parefeu;
#[cfg_attr(not(windows), allow(dead_code))] mod import;
#[cfg_attr(not(windows), allow(dead_code))] mod peint;
#[cfg_attr(not(windows), allow(dead_code))] mod sec;
#[cfg_attr(not(windows), allow(dead_code))] mod store;
#[cfg(windows)] mod app;
fn main() { #[cfg(windows)] app::lance(); #[cfg(not(windows))] eprintln!("Souffle utilise WebView2 : Windows seulement."); }
