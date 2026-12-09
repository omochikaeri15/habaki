#[cfg(target_os = "android")]
pub(crate) mod account;
#[cfg(target_os = "android")]
pub(crate) mod banners;
#[cfg(target_os = "android")]
pub(crate) mod club;
mod downloads;
#[cfg(target_os = "android")]
mod mailbox;
#[cfg(target_os = "android")]
pub(crate) mod maps;
#[cfg(target_os = "android")]
pub(crate) mod requests;
#[cfg(target_os = "android")]
pub(crate) mod restart;
#[cfg(target_os = "android")]
pub(crate) mod schedule;
#[cfg(target_os = "android")]
pub(crate) mod services;
#[cfg(target_os = "android")]
pub(crate) mod shop;
#[cfg(target_os = "android")]
pub(crate) mod views;
