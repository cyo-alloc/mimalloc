# Changelog

Before 0.1, any release can break the API.

## 0.0.3 - 2026-12-06

### Changed

- mimalloc v3.7.1, from v3.6.1.
- `MI_SECURE` levels mean what mimalloc v3.7 defines: level 1 now encodes free lists, and level 4 adds padding to each block. The table in the cyo-mimalloc documentation lists each level.
- A build with `MI_SECURE` at 1 or higher now ignores most `MIMALLOC_*` environment variables, as mimalloc v3.7 does. Set `MI_SECURE_ENV=0` to read them.
- A setuid or setgid process on Unix now ignores all `MIMALLOC_*` environment variables.

### Added

- `MI_SECURE=5`, mimalloc's `FULL` level, which adds a guard page after each mimalloc page.
- Build variable `MI_SECURE_ENV`, which decides whether mimalloc reads `MIMALLOC_*` environment variables.
- New variant `mi_option_mte` of `mi_option_t` in cyo-mimalloc-sys.

### Removed

- Variant `mi_option_unsafe_guarded_precise` of `mi_option_t` in cyo-mimalloc-sys. mimalloc v3.7 deprecated the option, and it has no effect.

## 0.0.2 - 2026-11-28

### Changed

- mimalloc v3.6.1, from v3.5.3.
- Renamed the variants of the enum `mi_option_t` in cyo-mimalloc-sys as mimalloc v3.6 names them: `mi_option_guarded_precise` to `mi_option_unsafe_guarded_precise`, `mi_option_minimal_purge_size` to `mi_option_arena_purge_min_size` and `mi_option_collect_merges_stats` to `mi_option_stats_merge_on_collect`.
- cyo-mimalloc-sys links `bcrypt` on Windows, which mimalloc v3.6 calls in a build that is not for the desktop.

### Added

- New variants of `mi_option_t` for the options of mimalloc v3.6: `mi_option_profile_alloc_interval`, `mi_option_profile_inuse_interval`, `mi_option_profile_time_interval`, `mi_option_profile_sample_rate`, `mi_option_stats_merge_threshold` and `mi_option_arena_purge_immediate_size`.
- New function `mi_free_size_aligned` in cyo-mimalloc-sys.

### Fixed

- New field `on_snapshot` of the struct `mi_profiler_t` in cyo-mimalloc-sys. Without it, mimalloc v3.6 reads past the end of a profiler built in Rust.

## 0.0.1 - 2026-09-26

### Added

- cyo-mimalloc and cyo-mimalloc-sys, forked from rustfs-mimalloc: bindings to mimalloc v3.5.3, a global allocator, and safe heaps.
