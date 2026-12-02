# emulators/rosemary

The FreeBSD Port for Rosemary

## Changes

> [!NOTE] 
> It is recommended to set the sysctl variable 
> `kern.proc_vmmap_skip_resident_count=1` instead of the below environment 
> variable if you are having performance issues. Superuser permission is 
> required.

The `ROSEMARY_REGION_COUNT_REUSE` environment variable 
[is patched](./files/patch-crates_starnix_src_sys_freebsd.rs) to accept 
duration values, in seconds. `REUSE_REGION_COUNT` was hardcoded to one second 
when the value was != 0 or otherwise unempty, but it has now been replaced with 
a function. Setting the environment variable to any non-numeric value (eg. 
`true`, `on`, etc.) is unsupported.

Higher values ease resource usage on lower-end hardware but can result in stale 
counts.

Default value: unset