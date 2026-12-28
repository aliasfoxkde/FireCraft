//! Format test implementations, split by concern.

#[path = "tests_impl/export_tests.rs"]
mod export_tests;

#[path = "tests_impl/helpers.rs"]
mod helpers;
pub(super) use helpers::{
    abgr, app_path_object, concatenated_mkts, core_path_object, core_with_object,
};

#[path = "tests_impl/gradient_tests.rs"]
mod gradient_tests;
