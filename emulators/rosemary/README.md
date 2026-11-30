# emulators/rosemary

The FreeBSD port for Rosemary

## Changes

- The `ROSEMARY_REGION_COUNT_REUSE` environment variable
[is now patched](./files/patch-crates_starnix_src_sys_freebsd.rs) to accept
duration values, in seconds. `REUSE_REGION_COUNT` was hardcoded to one second
when the value of the envwas != 0 or otherwise unempty, but now it has been
replaced with a function. Setting the environment variable to any non-numeric
value (eg. "true", "on", etc.) is unsupported. Higher values ease resource
usage on lower-end hardware but can result in stale counts. 
    - Default value: unset
