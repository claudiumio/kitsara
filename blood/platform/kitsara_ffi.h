#ifndef KITSARA_FFI_H
#define KITSARA_FFI_H

#include <stdint.h>

/* AppleSMC readings. Keys are FourCC values packed big-endian, like "Tp09". */
int32_t ks_smc_open(void);
void ks_smc_close(int32_t handle);
int32_t ks_smc_key_count(int32_t handle);
uint32_t ks_smc_key_by_index(int32_t handle, uint32_t index);
uint64_t ks_smc_key_info(int32_t handle, uint32_t key);
int32_t ks_smc_read(int32_t handle, uint32_t key, uint8_t *out, uint64_t cap);

/* Environment flag: returns 1 when the variable is set and not "0". */
int32_t ks_env_flag(const uint8_t *name, uint64_t len);

/* Machine info: kind 0 brand, 1 model. Returns bytes written or -1. */
int32_t ks_sys_info(int32_t kind, uint8_t *out, uint64_t cap);
/* kind 0 memsize, 1 logicalcpus, 2 physicalcpus, 3 perf cores, 4 efficiency cores. */
uint64_t ks_sys_u64(int32_t kind);

/* Menu bar item. Poll returns 0 none, 1 toggle window, 2 quit, 3 open, 4 storage, 5 alerts. */
int32_t ks_menubar_init(void);
void ks_menubar_destroy(void);
/* 1 while the item is on screen, so a hidden window can be opened again from it. */
int32_t ks_menubar_available(void);
void ks_menubar_set_title(const uint8_t *ptr, uint64_t len, uint8_t r, uint8_t g, uint8_t b, uint8_t a);
/* Tray icon: set -1 app icon, 100 static fox, 0 normal, 1 warm, 2 hot, 3 critical; frame index. */
void ks_menubar_set_icon(int32_t set, int32_t frame);
/* Whether critical temperature notifications are enabled in the tray menu. */
int32_t ks_menubar_alerts_enabled(void);
int32_t ks_menubar_toggle_alerts(void);
int32_t ks_menubar_poll(void);
void ks_app_activate(void);

/* Thermal pressure level from macOS notify: 0 Nominal .. 4 Sleeping, -1 unavailable. */
int32_t ks_thermal_pressure(void);

/* Per-core CPU load, refreshed between calls. Usage is percent * 1000 (0..100000). */
int32_t ks_cpu_refresh(void);
uint32_t ks_cpu_usage_x1000(int32_t index);
uint32_t ks_cpu_total_x1000(void);
uint32_t ks_cpu_freq_mhz(int32_t index);

/* Process list sampled between calls. CPU is share of the whole machine * 100. */
int32_t ks_proc_refresh(void);
uint32_t ks_proc_pid(int32_t index);
int32_t ks_proc_name(int32_t index, uint8_t *out, uint64_t cap);
uint64_t ks_proc_mem(int32_t index);
uint32_t ks_proc_cpu_x100(int32_t index);

/* Logical size of a directory tree in bytes. Entry and time budgets are shared by calls. */
void ks_dir_reset(uint64_t limit);
void ks_dir_set_time_budget(uint64_t ms);
int32_t ks_dir_exhausted(void);
uint64_t ks_dir_size(const uint8_t *path, uint64_t len, uint64_t max_entries);

/* Keychain generic-password entries, service br.com.claudio.kitsara.license.
   get returns bytes written (>=0), -2 not found, -3 unavailable, -1 error.
   set/delete return 0 success, -3 unavailable, -1 error. */
int32_t ks_keychain_get(const uint8_t *key, uint64_t key_len, uint8_t *out, uint64_t cap);
int32_t ks_keychain_set(const uint8_t *key, uint64_t key_len, const uint8_t *value, uint64_t value_len);
int32_t ks_keychain_delete(const uint8_t *key, uint64_t key_len);

/* Memory used and swap used in bytes. */
uint64_t ks_mem_used(void);
uint64_t ks_mem_swap_used(void);

/* Battery info: kind 0 percent or -1, 1 charging, 2 plugged, 3 present. */
int32_t ks_battery(int32_t kind);

/* Memory pressure reading (0..100), -1 unavailable. macOS: 100 - kern.memorystatus_level
   (share of RAM not available). Linux: PSI "some avg10" from /proc/pressure/memory
   (share of the last 10 s with tasks stalled on memory). */
int32_t ks_mem_pressure_pct(void);
/* GPU cores reported by AGXAccelerator, 0 when unavailable. */
uint64_t ks_gpu_cores(void);
/* GPU device utilization in percent * 1000 (0..100000), -1 unavailable. */
int32_t ks_gpu_usage_x1000(void);

/* macOS IOReport power and frequency sampler. Returns 0 when initialized, -1 unavailable. */
int32_t ks_power_init(void);
void ks_power_close(void);
int32_t ks_power_refresh(float smc_sys_w, float smc_ram_w);
int32_t ks_power_available(void);
/* Power watts: 0 CPU, 1 GPU, 2 ANE, 3 RAM, 4 chip, 5 system. Negative means unavailable. */
float ks_power_w(int32_t kind);
/* Frequency MHz: 0 CPU max, 1 GPU, 2 Performance, 3 Efficiency, 4 Super. 0 means unavailable. */
uint32_t ks_power_freq_mhz(int32_t kind);
/* Aggregate CPU/GPU scaled usage in percent * 1000 (0..100000), -1 unavailable. */
int32_t ks_power_cpu_usage_x1000(void);
int32_t ks_power_gpu_usage_x1000(void);
/* CPU tiers in the same order as the perflevel sysctls. */
int32_t ks_power_tier_count(void);
uint32_t ks_power_tier_char(int32_t tier);
uint32_t ks_power_tier_freq_mhz(int32_t tier);
int32_t ks_power_tier_core_count(int32_t tier);
int32_t ks_power_tier_core_usage_x1000(int32_t tier, int32_t core);
uint32_t ks_power_tier_core_freq_mhz(int32_t tier, int32_t core);
/* Whether the kernel reports running in a VM. */
int32_t ks_is_vm(void);
int32_t ks_is_mac(void);

/* CPU performance levels from sysctl. */
int32_t ks_perflevel_count(void);
int32_t ks_perflevel_name(int32_t index, uint8_t *out, uint64_t cap);
uint64_t ks_perflevel_cpus(int32_t index);

/* Root volume usage in bytes. */
uint64_t ks_disk_total(void);
uint64_t ks_disk_free(void);

/* Moves a path to the Trash and reveals it in Finder. 0 means success. */
int32_t ks_trash_path(const uint8_t *path, uint64_t len);
/* Same, writing the resulting Trash path into `out`. Returns bytes written or -1. */
int32_t ks_trash_path_out(const uint8_t *path, uint64_t len, uint8_t *out, uint64_t cap);
/* 1 when the item can be moved to the Trash without copying it to another disk. */
int32_t ks_trash_same_disk(const uint8_t *path, uint64_t len);
/* Latest change anywhere under a path, in Unix seconds, or -1 when it cannot be read in full. */
int64_t ks_newest_change(const uint8_t *path, uint64_t len);
int32_t ks_reveal_path(const uint8_t *path, uint64_t len);

/* Posts a user notification. Best effort: returns 0 when handed to the system. */
int32_t ks_notify(const uint8_t *title, uint64_t title_len, const uint8_t *body, uint64_t body_len);
int32_t ks_open_trash(const uint8_t *path, uint64_t len);
/* Full Disk Access probe: 1 granted/unknown, 0 denied. Linux always returns 1. */
int32_t ks_has_full_disk_access(const uint8_t *home, uint64_t len);
/* Directory readability probe: 1 readable, 0 permission denied, -1 other error. */
int32_t ks_dir_readable(const uint8_t *path, uint64_t len);
/* Temp ownership probe: 1 when the path and descendants belong to this user. Linux only; macOS returns 1. */
int32_t ks_temp_owned(const uint8_t *path, uint64_t len);
/* Finds the local AI helper beside the executable or in the dev tree. Returns bytes written or -1. */
int32_t ks_ai_helper_path(uint8_t *out, uint64_t cap);
/* Opens the macOS Full Disk Access settings pane. Linux returns -2. */
int32_t ks_open_privacy_settings(void);

#endif
