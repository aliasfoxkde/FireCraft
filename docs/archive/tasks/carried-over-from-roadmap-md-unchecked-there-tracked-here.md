# Carried over from ROADMAP.md (unchecked there, tracked here)

These are the items the roadmap still lists as unverified. They close in Phase 16/18 with
automated proof, not another manual pass.

- [x] ROADMAP 2.6 — drag/merge/dock/float/snap, no orphan groups, no panic on last group. *(Done 2026-11-26: closed by `panel_gestures_float_merge_stack_detach_snap_and_close` in harness.rs.)*
- [x] ROADMAP 3.3 — Intelligence unconfigured / invalid-key / success paths. *(Done 2026-11-25: closed by the 18.4 seven-test suite; live endpoint needs real credentials, recorded in 18.4.)*
- [x] ROADMAP 4.5 — built-in styles on single and multi-selection; every filter toggled and cleared. *(Done 2026-11-26: harness tests `styles_and_live_filters_apply_to_single_and_multi_selection` and `every_live_filter_kind_adds_toggles_and_clears_on_selection`.)*
- [~] ROADMAP 8.3 — Windows app-switch flash and full-screen toggling. *(Blocked: no Windows host in this environment, per D4; full-screen toggle itself is code-verified in harness tests.)*
- [~] ROADMAP 9.4 — taskbar Jump List entries on a real Windows shell. *(Blocked: no Windows host in this environment, per D4; `shell_windows.rs` code paths exist and are logged-and-ignored on failure.)*
- [x] ROADMAP 11.5 — remaining architecture candidates. *(Dispositioned 2026-11-25 via 18.5: Phase 17 extractions landed; remaining candidates deferred in the architecture review report.)*
