// SPDX-License-Identifier: GPL-3.0-or-later
//! Souffle: interface and safeguards around the Chromium engine of Windows (WebView2).
#![windows_subsystem = "windows"]
#[cfg_attr(not(windows), allow(dead_code))] mod adblock;
#[cfg_attr(not(windows), allow(dead_code))] #[path = "animation.rs"] mod anime;
#[cfg_attr(not(windows), allow(dead_code))] mod colors;
#[cfg_attr(not(windows), allow(dead_code))] #[path = "language.rs"] mod langue;
#[cfg_attr(not(windows), allow(dead_code))] #[path = "links.rs"] mod lien;
#[cfg(windows)] mod signature;
#[cfg_attr(not(windows), allow(dead_code))] #[path = "lists.rs"] mod listes;
#[cfg_attr(not(windows), allow(dead_code))] #[path = "update.rs"] mod maj;
#[cfg_attr(not(windows), allow(dead_code))] mod mcp;
#[cfg_attr(not(windows), allow(dead_code))] mod pages;
#[cfg_attr(not(windows), allow(dead_code))] #[path = "package.rs"] mod paquet;
#[cfg_attr(not(windows), allow(dead_code))] #[path = "firewall.rs"] mod parefeu;
#[cfg_attr(not(windows), allow(dead_code))] mod import;
#[cfg_attr(not(windows), allow(dead_code))] #[path = "paint.rs"] mod peint;
#[cfg_attr(not(windows), allow(dead_code))] #[path = "security.rs"] mod sec;
#[cfg_attr(not(windows), allow(dead_code))] #[path = "storage.rs"] mod store;
#[cfg_attr(not(windows), allow(dead_code))] #[path = "translate.rs"] mod traduit;
#[cfg_attr(not(windows), allow(dead_code))] #[path = "webstore.rs"] mod magasin;
#[cfg_attr(not(windows), allow(dead_code))] #[path = "scenery.rs"] mod paysage;
#[cfg(windows)] mod app;
fn main() { #[cfg(windows)] app::lance(); #[cfg(not(windows))] eprintln!("Souffle uses WebView2: Windows only."); }
