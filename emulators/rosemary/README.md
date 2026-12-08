# emulators/rosemary

The FreeBSD Port for Rosemary

## Troubleshooting

> [!IMPORTANT] 
> Superuser permission is required to modify sysctl variables.

### I keep getting lag spikes!

The `kern.proc_vmmap_skip_resident_count` sysctl variable is the most likely 
culprit here, which if set to `0` (default), will cause the memory for each 
process to be manually counted; the FreeBSD implementation is very inefficient 
here.

It is highly recommended to disable this with 
`sysctl kern.proc_vmmap_skip_resident_count=1`, or append to `/etc/sysctl.conf` 
for persistence after reboot.
