Let `ROSEMARY_REGION_COUNT_REUSE` be used to specify how many seconds the cache
lasts. Previously, this was hardcoded to one second when set to a value != 0.
Non-numeric values (eg. "true", "on", etc.) are not supported.
--- crates/starnix/src/sys/freebsd.rs.orig	2026-11-30 01:42:02 UTC
+++ crates/starnix/src/sys/freebsd.rs
@@ -248,33 +248,37 @@ fn vmentries(bytes: &[u8]) -> impl Iterator<Item = lib
     })
 }
 
-/// `ROSEMARY_REGION_COUNT_REUSE=1`: reuse a region count for up to
-/// [`REGION_COUNT_REUSE`]. `KERN_PROC_VMMAP` also counts every entry's resident
+/// `ROSEMARY_REGION_COUNT_REUSE=<seconds>`: reuse a region count for the amount
+/// of seconds specified. `KERN_PROC_VMMAP` also counts every entry's resident
 /// pages under the map lock, tens of milliseconds in a game's address space,
 /// and engines poll the count several times a second. Off by default, as the
 /// count can then be out of date.
 const REGION_COUNT_REUSE_ENV: &str = "ROSEMARY_REGION_COUNT_REUSE";
 
-/// How long a region count is reused when [`REGION_COUNT_REUSE_ENV`] asks.
-const REGION_COUNT_REUSE: Duration = Duration::from_secs(1);
-
-fn reuse_region_count() -> bool {
-    static ON: OnceLock<bool> = OnceLock::new();
-    *ON.get_or_init(|| std::env::var_os(REGION_COUNT_REUSE_ENV).is_some_and(|v| v != "0"))
+/// How long a region count is reused when [`REGION_COUNT_REUSE_ENV`] is set.
+fn reuse_region_count() -> Option<Duration> {
+    static TTL: OnceLock<Option<Duration>> = OnceLock::new();
+    *TTL.get_or_init(|| {
+        std::env::var(REGION_COUNT_REUSE_ENV)
+            .ok()
+            .and_then(|v| v.trim().parse::<f64>().ok())
+            .filter(|s| s.is_finite() && *s > 0.0)
+            .map(Duration::from_secs_f64)
+    })
 }
 
 pub fn region_count(pid: i32) -> Option<u32> {
-    if !reuse_region_count() {
+    let Some(ttl) = reuse_region_count() else {
         return regions(pid).ok().map(|regions| regions.len() as u32);
-    }
-    // FIXME (ACCURACY): the count can be up to `REGION_COUNT_REUSE` old.
+    };
+    // FIXME (ACCURACY): the count can be up to `ttl` old.
     // Held across the walk so concurrent callers share one instead of each
     // contending for the map lock.
     static LAST: Mutex<Option<(i32, Instant, u32)>> = Mutex::new(None);
     let mut last = LAST.lock().unwrap_or_else(PoisonError::into_inner);
     if let Some((counted, when, count)) = *last
         && counted == pid
-        && when.elapsed() < REGION_COUNT_REUSE
+        && when.elapsed() < ttl
     {
         return Some(count);
     }
