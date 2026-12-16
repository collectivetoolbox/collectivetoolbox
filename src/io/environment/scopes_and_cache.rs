// SPDX-License-Identifier: AGPL-3.0-or-later
/*
This file is part of Collective Toolbox, a database and document workspace and utilities.
Copyright (C) 2026 Collective Toolbox Developers
Contact: info@collectivetoolbox.com

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version.

This program is distributed in the hope that it will be useful, but WITHOUT ANY
WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.

You should have received a copy of the GNU Affero General Public License along
with this program.  If not, see <https://www.gnu.org/licenses/>.
*/

//! Boot-cached environment state, thread/global [`EnvironmentScope`] overrides, and epoch-cached quick capture.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

/// Capture a snapshot of the current execution environment as an
/// [`EnvDescription`].
pub fn capture() -> EnvDescription {
    EnvDescription::capture()
}

static BOOT_CACHED_ENV: RwLock<Option<Arc<EnvDescription>>> = RwLock::new(None);
static BOOT_ENV_INIT_MUTEX: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Initializes and caches the startup boot environment using a full (slow)
/// environment capture.
pub fn init_boot_env() -> Arc<EnvDescription> {
    if let Some(cached) = get_boot_cached_env() {
        return cached;
    }
    // Reason for fallback: poisoned lock error retains mutex guard so concurrent boot environment initializations still serialize
    let _init_guard = BOOT_ENV_INIT_MUTEX.lock().unwrap_or_else(|error| {
        warn!("Recovering poisoned boot environment init mutex");
        error.into_inner()
    });
    if let Some(cached) = get_boot_cached_env() {
        return cached;
    }
    let env = Arc::new(EnvDescription::capture());
    // Reason for fallback: poisoned lock error retains inner cache data so startup boot environment remains accessible across threads
    let mut lock = BOOT_CACHED_ENV.write().unwrap_or_else(|error| {
        warn!("Recovering poisoned boot environment cache");
        error.into_inner()
    });
    *lock = Some(Arc::clone(&env));
    env
}

/// Returns the boot-cached environment recorded during workspace startup, if present.
pub fn get_boot_cached_env() -> Option<Arc<EnvDescription>> {
    // Reason for fallback: poisoned lock error retains inner cache data so startup boot environment remains readable
    let lock = BOOT_CACHED_ENV.read().unwrap_or_else(|error| {
        warn!("Recovering poisoned boot environment cache");
        error.into_inner()
    });
    lock.as_ref().map(Arc::clone)
}

/// Reset the boot-cached environment (primarily used for test isolation).
pub fn reset_boot_cached_env() {
    // Reason for fallback: poisoned lock error retains inner cache data to permit resetting the boot cache for test isolation
    let mut lock = BOOT_CACHED_ENV.write().unwrap_or_else(|error| {
        warn!("Recovering poisoned boot environment cache");
        error.into_inner()
    });
    *lock = None;
}

/// Capture a quick snapshot of the current execution environment as an
/// [`EnvDescription`], omitting slow or network-dependent queries unless
/// already cached.
///
/// If called after a full workspace boot, returns the cached value that was
/// recorded during startup.
pub fn capture_quick() -> EnvDescription {
    if let Some(cached) = get_boot_cached_env() {
        return (*cached).clone();
    }
    EnvDescription::capture_quick()
}

#[derive(Clone, Debug)]
struct ScopeSlot {
    env: Arc<OnceLock<Arc<EnvDescription>>>,
    capture: fn() -> EnvDescription,
}

impl ScopeSlot {
    fn concrete(env: Arc<EnvDescription>) -> Self {
        Self {
            env: Arc::new(OnceLock::from(env)),
            capture: capture_quick,
        }
    }

    fn lazy(capture: fn() -> EnvDescription) -> Self {
        Self {
            env: Arc::new(OnceLock::new()),
            capture,
        }
    }

    fn resolve(&self) -> Arc<EnvDescription> {
        Arc::clone(self.env.get_or_init(|| {
            if let Some(cached) = get_boot_cached_env() {
                cached
            } else {
                Arc::new((self.capture)())
            }
        }))
    }
}

static GLOBAL_OPERATION_ENV: RwLock<Option<ScopeSlot>> = RwLock::new(None);
static OPERATION_EPOCH: AtomicU64 = AtomicU64::new(1);

thread_local! {
    static ACTIVE_SCOPE: RefCell<Option<ScopeSlot>> =
        const { RefCell::new(None) };
    static EPOCH_CACHE: RefCell<(u64, Option<Arc<EnvDescription>>)> =
        const { RefCell::new((0, None)) };
}

/// An RAII guard that establishes an active [`EnvDescription`] scope for the
/// current thread's operation.
///
/// While this scope is active, calls to [`capture_quick_arc()`] will return this
/// exact [`Arc<EnvDescription>`] without re-probing or allocating.
#[derive(Debug)]
pub struct EnvironmentScope {
    previous: Option<ScopeSlot>,
}

impl EnvironmentScope {
    /// Enters a new thread-local environment scope with the given environment.
    pub fn enter(env: Arc<EnvDescription>) -> Self {
        Self::enter_slot(ScopeSlot::concrete(env))
    }

    /// Enters a thread-local scope that lazily captures a quick environment
    /// snapshot only upon first access.
    pub fn enter_fresh() -> Self {
        Self::enter_slot(ScopeSlot::lazy(capture_quick))
    }

    /// Enters a thread-local scope that lazily captures a full environment
    /// snapshot (including network queries) only upon first access, or reuses
    /// the workspace startup snapshot if available.
    pub fn enter_full() -> Self {
        Self::enter_slot(ScopeSlot::lazy(capture))
    }

    fn enter_slot(slot: ScopeSlot) -> Self {
        let previous =
            ACTIVE_SCOPE.with(|scope| scope.borrow_mut().replace(slot));
        Self { previous }
    }
}

impl Drop for EnvironmentScope {
    fn drop(&mut self) {
        ACTIVE_SCOPE.with(|scope| {
            *scope.borrow_mut() = self.previous.take();
        });
    }
}

/// An RAII guard that establishes an active [`EnvDescription`] process-wide for
/// multi-threaded operations (such as parallel directory traversal).
#[derive(Debug)]
pub struct GlobalEnvironmentScope {
    previous: Option<ScopeSlot>,
}

impl GlobalEnvironmentScope {
    /// Enters a process-wide environment scope with the given environment.
    pub fn enter(env: Arc<EnvDescription>) -> Self {
        Self::enter_slot(ScopeSlot::concrete(env))
    }

    /// Enters a process-wide scope that lazily captures a quick environment
    /// snapshot only upon first access.
    pub fn enter_fresh() -> Self {
        Self::enter_slot(ScopeSlot::lazy(capture_quick))
    }

    /// Enters a process-wide scope that lazily captures a full environment
    /// snapshot (including network queries) only upon first access, or reuses
    /// the workspace startup snapshot if available.
    pub fn enter_full() -> Self {
        Self::enter_slot(ScopeSlot::lazy(capture))
    }

    fn enter_slot(slot: ScopeSlot) -> Self {
        // Reason for fallback: poisoned lock error retains previous operation scope state so new scope entry can still be registered
        let mut lock = GLOBAL_OPERATION_ENV.write().unwrap_or_else(|error| {
            warn!("Recovering poisoned operation environment scope");
            error.into_inner()
        });
        let previous = lock.replace(slot);
        Self { previous }
    }
}

impl Drop for GlobalEnvironmentScope {
    fn drop(&mut self) {
        // Reason for fallback: poisoned lock error retains scope state so drop can restore the previous operation environment
        let mut lock = GLOBAL_OPERATION_ENV.write().unwrap_or_else(|error| {
            warn!("Recovering poisoned operation environment scope");
            error.into_inner()
        });
        *lock = self.previous.take();
    }
}

/// Executes a closure within an active thread-local [`EnvironmentScope`].
pub fn with_environment_scope<F, R>(env: Arc<EnvDescription>, f: F) -> R
where
    F: FnOnce() -> R,
{
    let _guard = EnvironmentScope::enter(env);
    f()
}

/// Executes a closure within an active process-wide [`GlobalEnvironmentScope`].
pub fn with_global_environment_scope<F, R>(env: Arc<EnvDescription>, f: F) -> R
where
    F: FnOnce() -> R,
{
    let _guard = GlobalEnvironmentScope::enter(env);
    f()
}

/// Increments the operation epoch, causing any subsequent unscoped calls to
/// [`capture_quick_arc()`] to capture a fresh [`EnvDescription`] snapshot.
///
/// Note that this does NOT reset or clear global slow/network caches (such as
/// public/local IPv4 or server time offset), which remain cached across
/// operations.
pub fn advance_operation_epoch() -> u64 {
    OPERATION_EPOCH
        .fetch_add(1, Ordering::SeqCst)
        .wrapping_add(1)
}

/// Invalidate the unscoped quick environment snapshot cache without resetting
/// slow network-sourced caches.
pub fn reset_quick_env_cache() {
    let _ = advance_operation_epoch();
}

/// Returns a shared [`Arc<EnvDescription>`] snapshot of the current
/// environment.
///
/// Prioritizes:
/// 1. An active thread-local [`EnvironmentScope`].
/// 2. An active process-wide [`GlobalEnvironmentScope`].
/// 3. The boot-cached environment recorded during workspace startup, if present.
/// 4. An unscoped thread-local epoch cache (invalidated per-operation via
///    [`advance_operation_epoch()`] or [`reset_quick_env_cache()`]).
pub fn capture_quick_arc() -> Arc<EnvDescription> {
    if let Some(slot) = ACTIVE_SCOPE.with(|scope| scope.borrow().clone()) {
        return slot.resolve();
    }

    // Reason for fallback: poisoned lock error retains active global scope slot so quick environment capture can resolve it
    let slot = GLOBAL_OPERATION_ENV
        .read()
        .unwrap_or_else(|error| {
            warn!("Recovering poisoned operation environment scope");
            error.into_inner()
        })
        .clone();
    if let Some(slot) = slot {
        return slot.resolve();
    }

    if let Some(cached) = get_boot_cached_env() {
        return cached;
    }

    let current_epoch = OPERATION_EPOCH.load(Ordering::Relaxed);
    if let Some(env) = EPOCH_CACHE.with(|cache| {
        let borrow = cache.borrow();
        if borrow.0 == current_epoch {
            borrow.1.as_ref().map(Arc::clone)
        } else {
            None
        }
    }) {
        return env;
    }

    let fresh = Arc::new(capture_quick());
    EPOCH_CACHE.with(|cache| {
        *cache.borrow_mut() = (current_epoch, Some(Arc::clone(&fresh)));
    });
    fresh
}

#[cfg(test)]
#[allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::unwrap_in_result,
    clippy::panic_in_result_fn,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "Standard repository test boilerplate"
)]
mod tests {
    use super::*;

    static ENV_TEST_MUTEX: std::sync::Mutex<()> = std::sync::Mutex::new(());


    #[crate::ctb_test]
    fn test_process_role_tracking() {
        let _lock = ENV_TEST_MUTEX
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        reset_process_role_for_testing();
        assert_eq!(get_process_role(), ProcessRole::Unknown);
        assert!(!is_cli_lightweight());
        assert!(!is_workspace());
        assert!(!is_workspace_main_process());
        assert!(!is_service_subprocess());

        set_process_role(ProcessRole::LightweightCli);
        assert_eq!(get_process_role(), ProcessRole::LightweightCli);
        assert!(is_cli_lightweight());
        assert!(!is_workspace());
        assert!(!is_workspace_main_process());
        assert!(!is_service_subprocess());

        set_process_role(ProcessRole::WorkspaceMain);
        assert_eq!(get_process_role(), ProcessRole::WorkspaceMain);
        assert!(!is_cli_lightweight());
        assert!(is_workspace());
        assert!(is_workspace_main_process());
        assert!(!is_service_subprocess());

        set_process_role(ProcessRole::ServiceSubprocess);
        assert_eq!(get_process_role(), ProcessRole::ServiceSubprocess);
        assert!(!is_cli_lightweight());
        assert!(is_workspace());
        assert!(!is_workspace_main_process());
        assert!(is_service_subprocess());

        reset_process_role_for_testing();
        assert_eq!(get_process_role(), ProcessRole::Unknown);
    }

    #[crate::ctb_test]
    fn test_env_cache_reset() {
        let _lock = ENV_TEST_MUTEX
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // Calling env_cache_reset flushes and refills caches
        env_cache_reset();

        // If local IPv4 is available, cached should be present
        if let Ok(ip) = local_ipv4() {
            let cached = CACHED_LOCAL_IPV4.read().unwrap();
            assert_eq!(*cached, Some(ip));
        }

        // Quick capture should now reflect cached values if available
        let quick = capture_quick();
        assert_eq!(quick.os, os());
        assert!(quick.system_time_resolution_nanos.is_some());
    }

    #[crate::ctb_test]
    fn test_capture_quick_arc() {
        let _lock = ENV_TEST_MUTEX
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        reset_boot_cached_env();
        // Repeated calls within the same epoch share the exact same Arc
        let arc1 = capture_quick_arc();
        let arc2 = capture_quick_arc();
        assert!(Arc::ptr_eq(&arc1, &arc2));
        assert_eq!(arc1.os, os());

        // Advancing the operation epoch forces a fresh Arc snapshot for subsequent operations
        let _ = advance_operation_epoch();
        let arc3 = capture_quick_arc();
        assert!(!Arc::ptr_eq(&arc1, &arc3));
        let arc4 = capture_quick_arc();
        assert!(Arc::ptr_eq(&arc3, &arc4));

        // Thread-local EnvironmentScope overrides unscoped caching
        let custom_env = Arc::new(capture_quick());
        {
            let _scope = EnvironmentScope::enter(Arc::clone(&custom_env));
            let scoped = capture_quick_arc();
            assert!(Arc::ptr_eq(&scoped, &custom_env));
        }
        // Exiting the scope restores previous behavior
        let after_scope = capture_quick_arc();
        assert!(!Arc::ptr_eq(&after_scope, &custom_env));

        // GlobalEnvironmentScope works across threads
        let global_custom = Arc::new(capture_quick());
        {
            let _global_scope =
                GlobalEnvironmentScope::enter(Arc::clone(&global_custom));
            let current = capture_quick_arc();
            assert!(Arc::ptr_eq(&current, &global_custom));
        }

        // Verify that advancing the operation epoch does NOT clear slow network caches
        if let Ok(ip) = cached_local_ipv4() {
            let cached = CACHED_LOCAL_IPV4.read().unwrap();
            assert_eq!(*cached, Some(ip));
            let _ = advance_operation_epoch();
            let cached_after = CACHED_LOCAL_IPV4.read().unwrap();
            assert_eq!(*cached_after, Some(ip));
        }
    }

    #[crate::ctb_test]
    fn test_boot_cached_env() {
        let _lock = ENV_TEST_MUTEX
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        reset_boot_cached_env();
        assert!(get_boot_cached_env().is_none());

        // Initializing boot env populates cache
        let boot_env = init_boot_env();
        assert!(get_boot_cached_env().is_some());
        let cached = get_boot_cached_env().unwrap();
        assert!(Arc::ptr_eq(&boot_env, &cached));

        // capture_quick_arc returns the boot-cached env directly
        let quick_arc = capture_quick_arc();
        assert!(Arc::ptr_eq(&quick_arc, &boot_env));

        // capture_quick returns a clone of the boot-cached env
        let quick = capture_quick();
        assert_eq!(quick, *boot_env);

        for full in [false, true] {
            let _scope = if full {
                GlobalEnvironmentScope::enter_full()
            } else {
                GlobalEnvironmentScope::enter_fresh()
            };
            assert!(Arc::ptr_eq(&capture_quick_arc(), &boot_env));
        }

        env_cache_reset();
        let refreshed = get_boot_cached_env().unwrap();
        assert!(!Arc::ptr_eq(&refreshed, &boot_env));
        assert!(Arc::ptr_eq(&capture_quick_arc(), &refreshed));

        // Reset clears it
        reset_boot_cached_env();
        assert!(get_boot_cached_env().is_none());
    }

    #[crate::ctb_test]
    fn test_lazy_scopes() {
        let _lock = ENV_TEST_MUTEX
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        reset_boot_cached_env();

        // 1. Thread-local lazy scope: enter_fresh lazily resolves on first capture_quick_arc
        {
            let _scope = EnvironmentScope::enter_fresh();
            ACTIVE_SCOPE.with(|scope| {
                assert!(scope.borrow().as_ref().unwrap().env.get().is_none());
            });
            let arc1 = capture_quick_arc();
            let arc2 = capture_quick_arc();
            assert!(Arc::ptr_eq(&arc1, &arc2));
        }

        // 2. Process-wide lazy scope: successive enter_fresh scopes get distinct snapshots
        let arc_op1 = {
            let _scope1 = GlobalEnvironmentScope::enter_fresh();
            capture_quick_arc()
        };
        let arc_op2 = {
            let _scope2 = GlobalEnvironmentScope::enter_fresh();
            capture_quick_arc()
        };
        assert!(!Arc::ptr_eq(&arc_op1, &arc_op2));

        // 3. enter_full lazily resolves full provenance
        {
            let _scope_full = GlobalEnvironmentScope::enter_full();
            assert!(
                GLOBAL_OPERATION_ENV
                    .read()
                    .unwrap()
                    .as_ref()
                    .unwrap()
                    .env
                    .get()
                    .is_none()
            );
            let arc_full = capture_quick_arc();
            assert_eq!(arc_full.os, os());
            assert!(Arc::ptr_eq(&capture_quick_arc(), &arc_full));
        }
    }

    #[crate::ctb_test]
    fn test_lazy_slot_captures_once_across_threads() {
        static CAPTURES: std::sync::atomic::AtomicUsize =
            std::sync::atomic::AtomicUsize::new(0);

        fn counted_capture() -> EnvDescription {
            CAPTURES.fetch_add(1, Ordering::SeqCst);
            EnvDescription::default()
        }

        let _lock = ENV_TEST_MUTEX
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        reset_boot_cached_env();
        CAPTURES.store(0, Ordering::SeqCst);
        let slot = ScopeSlot::lazy(counted_capture);
        assert_eq!(CAPTURES.load(Ordering::SeqCst), 0);
        let handles: Vec<_> = (0..8)
            .map(|_| {
                let slot = slot.clone();
                std::thread::spawn(move || slot.resolve())
            })
            .collect();
        let env = slot.resolve();
        for handle in handles {
            assert!(Arc::ptr_eq(&env, &handle.join().unwrap()));
        }
        assert_eq!(CAPTURES.load(Ordering::SeqCst), 1);
    }

    #[crate::ctb_test]
    fn test_quick_capture_preserves_cached_network_metadata() {
        let _lock = ENV_TEST_MUTEX
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        reset_boot_cached_env();
        let v4 = Ipv4Addr::new(192, 0, 2, 1);
        let v6 = Ipv6Addr::LOCALHOST;
        let previous_v4 = CACHED_PUBLIC_IPV4.write().unwrap().replace(v4);
        let previous_v6 = CACHED_PUBLIC_IPV6.write().unwrap().replace(v6);
        let previous_offset = CACHED_SERVER_TIME_OFFSET_NANOS
            .write()
            .unwrap()
            .replace(123);

        let quick = capture_quick();
        *CACHED_PUBLIC_IPV4.write().unwrap() = previous_v4;
        *CACHED_PUBLIC_IPV6.write().unwrap() = previous_v6;
        *CACHED_SERVER_TIME_OFFSET_NANOS.write().unwrap() = previous_offset;

        assert_eq!(quick.public_ipv4(), Some(v4));
        assert_eq!(quick.public_ipv6(), Some(v6));
        assert_eq!(quick.server_system_time_offset_nanos, Some(123));
    }


    #[crate::ctb_test]
    fn test_capture_quick_uses_detection() {
        let _lock = ENV_TEST_MUTEX
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        reset_quick_env_cache();
        let desc = EnvDescription::capture_quick();
        let ident = desc.identity();
        let caps = desc.capabilities();

        assert_eq!(desc.is_gui(), is_gui());
        assert_eq!(desc.is_linux(), is_linux());
        assert_eq!(desc.is_windows(), is_windows());
        assert_eq!(desc.is_unix(), is_unix());
        assert_eq!(desc.is_darwin(), is_darwin());
        assert_eq!(desc.is_bsd(), is_bsd());
        assert_eq!(
            desc.has_format(FormatId::RasterDisplay),
            caps.device_caps.contains(&FormatId::RasterDisplay)
        );
        assert_eq!(
            desc.has_format(FormatId::RenderModeInteractive),
            caps.render_modes.contains(&FormatId::RenderModeInteractive)
        );
        if let Some(os) = ident.os {
            assert!(desc.is_os_compatible(os));
        }
        if let Some(kernel) = ident.kernel {
            assert!(desc.is_os_compatible(kernel));
        }
    }
}
