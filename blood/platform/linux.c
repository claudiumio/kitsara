#define _XOPEN_SOURCE 700
#define _DEFAULT_SOURCE
#include <ctype.h>
#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <sys/stat.h>
#include <sys/statvfs.h>
#include <sys/sysinfo.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

#include "kitsara_ffi.h"

int32_t ks_smc_open(void) { return 0; }
void ks_smc_close(int32_t handle) { (void)handle; }
int32_t ks_smc_key_count(int32_t handle) {
    (void)handle;
    return -1;
}
uint32_t ks_smc_key_by_index(int32_t handle, uint32_t index) {
    (void)handle;
    (void)index;
    return 0;
}
uint64_t ks_smc_key_info(int32_t handle, uint32_t key) {
    (void)handle;
    (void)key;
    return 0;
}
int32_t ks_smc_read(int32_t handle, uint32_t key, uint8_t *out, uint64_t cap) {
    (void)handle;
    (void)key;
    (void)out;
    (void)cap;
    return -1;
}

static int read_text_file(const char *path, char *out, size_t cap) {
    if (out == NULL || cap == 0) { return -1; }
    int fd = open(path, O_RDONLY | O_CLOEXEC);
    if (fd < 0) { return -1; }
    size_t used = 0;
    while (used + 1 < cap) {
        ssize_t n = read(fd, out + used, cap - 1 - used);
        if (n < 0) {
            if (errno == EINTR) { continue; }
            close(fd);
            return -1;
        }
        if (n == 0) { break; }
        used += (size_t)n;
    }
    close(fd);
    out[used] = '\0';
    return (int)used;
}

static char *trim_text(char *text) {
    while (*text != '\0' && isspace((unsigned char)*text)) { text++; }
    size_t len = strlen(text);
    while (len > 0 && isspace((unsigned char)text[len - 1])) { len--; }
    text[len] = '\0';
    return text;
}

static int read_u64_file(const char *path, uint64_t *out) {
    char buf[128];
    if (read_text_file(path, buf, sizeof(buf)) <= 0) { return -1; }
    char *text = trim_text(buf);
    if (*text == '\0') { return -1; }
    char *end = NULL;
    errno = 0;
    unsigned long long value = strtoull(text, &end, 10);
    if (errno != 0 || end == text || *end != '\0') { return -1; }
    *out = (uint64_t)value;
    return 0;
}

int32_t ks_env_flag(const uint8_t *name, uint64_t len) {
    if (name == NULL || len == 0 || len >= 64) {
        return 0;
    }
    char key[64];
    memcpy(key, name, (size_t)len);
    key[len] = '\0';
    const char *value = getenv(key);
    if (value == NULL || value[0] == '\0' || strcmp(value, "0") == 0) {
        return 0;
    }
    return 1;
}

/* ---- Machine identity and memory --------------------------------------- */

static int cpuinfo_field(const char *field, char *out, size_t cap) {
    char buf[65536];
    if (read_text_file("/proc/cpuinfo", buf, sizeof(buf)) <= 0) { return -1; }
    size_t flen = strlen(field);
    char *save = NULL;
    for (char *line = strtok_r(buf, "\n", &save); line != NULL; line = strtok_r(NULL, "\n", &save)) {
        if (strncmp(line, field, flen) != 0) { continue; }
        char *colon = strchr(line, ':');
        if (colon == NULL) { continue; }
        char *value = trim_text(colon + 1);
        if (*value == '\0') { continue; }
        size_t n = strlen(value);
        if (n >= cap) { n = cap - 1; }
        memcpy(out, value, n);
        out[n] = '\0';
        return (int)n;
    }
    return -1;
}

int32_t ks_sys_info(int32_t kind, uint8_t *out, uint64_t cap) {
    if (out == NULL || cap == 0) { return -1; }
    char value[256] = {0};
    if (kind == 0) {
        if (cpuinfo_field("model name", value, sizeof(value)) < 0 &&
            cpuinfo_field("Hardware", value, sizeof(value)) < 0 &&
            cpuinfo_field("Processor", value, sizeof(value)) < 0) {
            snprintf(value, sizeof(value), "Linux CPU");
        }
    } else if (kind == 1) {
        const char *paths[] = {
            "/sys/class/dmi/id/product_name",
            "/sys/class/dmi/id/board_name",
        };
        int found = 0;
        for (size_t i = 0; i < sizeof(paths) / sizeof(paths[0]); i++) {
            char buf[256];
            if (read_text_file(paths[i], buf, sizeof(buf)) > 0) {
                char *text = trim_text(buf);
                if (*text != '\0') {
                    snprintf(value, sizeof(value), "%s", text);
                    found = 1;
                    break;
                }
            }
        }
        if (!found) { snprintf(value, sizeof(value), "Linux"); }
    } else {
        return -1;
    }
    size_t len = strlen(value);
    if (len > cap) { len = (size_t)cap; }
    memcpy(out, value, len);
    return (int32_t)len;
}

typedef struct {
    uint64_t total_kb;
    uint64_t available_kb;
    uint64_t free_kb;
    uint64_t buffers_kb;
    uint64_t cached_kb;
    uint64_t swap_total_kb;
    uint64_t swap_free_kb;
} MemInfo;

static int read_meminfo(MemInfo *info) {
    char buf[8192];
    if (read_text_file("/proc/meminfo", buf, sizeof(buf)) <= 0) { return -1; }
    memset(info, 0, sizeof(*info));
    char *save = NULL;
    for (char *line = strtok_r(buf, "\n", &save); line != NULL; line = strtok_r(NULL, "\n", &save)) {
        char name[64];
        unsigned long long value = 0;
        if (sscanf(line, "%63[^:]: %llu", name, &value) != 2) { continue; }
        if (strcmp(name, "MemTotal") == 0) { info->total_kb = value; }
        else if (strcmp(name, "MemAvailable") == 0) { info->available_kb = value; }
        else if (strcmp(name, "MemFree") == 0) { info->free_kb = value; }
        else if (strcmp(name, "Buffers") == 0) { info->buffers_kb = value; }
        else if (strcmp(name, "Cached") == 0) { info->cached_kb = value; }
        else if (strcmp(name, "SwapTotal") == 0) { info->swap_total_kb = value; }
        else if (strcmp(name, "SwapFree") == 0) { info->swap_free_kb = value; }
    }
    if (info->available_kb == 0 && info->total_kb > 0) {
        uint64_t reclaim = info->free_kb + info->buffers_kb + info->cached_kb;
        info->available_kb = reclaim < info->total_kb ? reclaim : info->total_kb;
    }
    return info->total_kb > 0 ? 0 : -1;
}

uint64_t ks_sys_u64(int32_t kind) {
    if (kind == 0) {
        MemInfo info;
        if (read_meminfo(&info) == 0) {
            return info.total_kb * 1024u;
        }
        struct sysinfo si;
        if (sysinfo(&si) == 0) {
            return (uint64_t)si.totalram * (uint64_t)si.mem_unit;
        }
        return 0;
    }
    if (kind == 1) {
        long n = sysconf(_SC_NPROCESSORS_ONLN);
        return n > 0 ? (uint64_t)n : 0;
    }
    if (kind == 2) {
        char buf[4096];
        if (read_text_file("/proc/cpuinfo", buf, sizeof(buf)) <= 0) { return 0; }
        long cores = 0;
        char *save = NULL;
        for (char *line = strtok_r(buf, "\n", &save); line != NULL; line = strtok_r(NULL, "\n", &save)) {
            if (strncmp(line, "cpu cores", 9) == 0) {
                char *colon = strchr(line, ':');
                if (colon != NULL) {
                    long v = strtol(colon + 1, NULL, 10);
                    if (v > cores) { cores = v; }
                }
            }
        }
        return cores > 0 ? (uint64_t)cores : 0;
    }
    return 0;
}

uint64_t ks_mem_used(void) {
    MemInfo info;
    if (read_meminfo(&info) != 0) { return 0; }
    if (info.available_kb > info.total_kb) { return 0; }
    return (info.total_kb - info.available_kb) * 1024u;
}

uint64_t ks_mem_swap_used(void) {
    MemInfo info;
    if (read_meminfo(&info) != 0) { return 0; }
    if (info.swap_free_kb > info.swap_total_kb) { return 0; }
    return (info.swap_total_kb - info.swap_free_kb) * 1024u;
}

int32_t ks_mem_pressure_pct(void) {
    char buf[512];
    if (read_text_file("/proc/pressure/memory", buf, sizeof(buf)) <= 0) { return -1; }
    char *save = NULL;
    for (char *line = strtok_r(buf, "\n", &save); line != NULL; line = strtok_r(NULL, "\n", &save)) {
        if (strncmp(line, "some ", 5) != 0) { continue; }
        char *found = strstr(line, "avg10=");
        if (found == NULL) { continue; }
        found += 6;
        char *end = NULL;
        double value = strtod(found, &end);
        if (end == found) { return -1; }
        if (value < 0.0) { value = 0.0; }
        if (value > 100.0) { value = 100.0; }
        return (int32_t)(value + 0.5);
    }
    return -1;
}

/* ---- CPU usage and frequency ------------------------------------------- */

#define KS_MAX_CPU 256
static uint64_t g_cpu_prev_busy[KS_MAX_CPU];
static uint64_t g_cpu_prev_total[KS_MAX_CPU];
static uint32_t g_cpu_usage_x1000[KS_MAX_CPU];
static uint32_t g_cpu_freq_mhz[KS_MAX_CPU];
static uint32_t g_cpu_total_x1000 = 0;
static int32_t g_cpu_count = 0;
static int32_t g_cpu_primed = 0;

static void read_cpuinfo_freqs(void) {
    char buf[65536];
    if (read_text_file("/proc/cpuinfo", buf, sizeof(buf)) <= 0) { return; }
    int current = -1;
    char *save = NULL;
    for (char *line = strtok_r(buf, "\n", &save); line != NULL; line = strtok_r(NULL, "\n", &save)) {
        if (strncmp(line, "processor", 9) == 0) {
            char *colon = strchr(line, ':');
            if (colon != NULL) { current = (int)strtol(colon + 1, NULL, 10); }
        } else if (strncmp(line, "cpu MHz", 7) == 0 && current >= 0 && current < KS_MAX_CPU) {
            char *colon = strchr(line, ':');
            if (colon != NULL) {
                double mhz = strtod(colon + 1, NULL);
                if (mhz > 0.0 && g_cpu_freq_mhz[current] == 0) {
                    g_cpu_freq_mhz[current] = (uint32_t)(mhz + 0.5);
                }
            }
        }
    }
}

int32_t ks_cpu_refresh(void) {
    char buf[65536];
    if (read_text_file("/proc/stat", buf, sizeof(buf)) <= 0) {
        char *save = NULL;
        (void)save;
        return g_cpu_count;
    }
    memset(g_cpu_freq_mhz, 0, sizeof(g_cpu_freq_mhz));
    int32_t count = 0;
    int need_cpuinfo = 0;
    uint64_t sum_busy_delta = 0;
    uint64_t sum_total_delta = 0;
    char *save = NULL;
    for (char *line = strtok_r(buf, "\n", &save); line != NULL; line = strtok_r(NULL, "\n", &save)) {
        if (strncmp(line, "cpu", 3) != 0) { continue; }
        const char *p = line + 3;
        if (*p < '0' || *p > '9') { continue; }
        char *end = NULL;
        long index = strtol(p, &end, 10);
        if (index < 0 || index >= KS_MAX_CPU) { continue; }
        unsigned long long values[10] = {0};
        int n = 0;
        char *q = end;
        while (n < 10) {
            while (*q == ' ' || *q == '\t') { q++; }
            if (*q == '\0') { break; }
            char *next = NULL;
            values[n] = strtoull(q, &next, 10);
            if (next == q) { break; }
            q = next;
            n++;
        }
        if (n < 4) { continue; }
        uint64_t idle = values[3] + (n > 4 ? values[4] : 0);
        uint64_t busy = values[0] + values[1] + values[2] + (n > 5 ? values[5] : 0) +
                        (n > 6 ? values[6] : 0) + (n > 7 ? values[7] : 0);
        uint64_t total = busy + idle;
        uint32_t pct = 0;
        uint64_t dbusy = 0;
        uint64_t dtotal = 0;
        if (g_cpu_primed) {
            if (busy >= g_cpu_prev_busy[index] && total >= g_cpu_prev_total[index]) {
                dbusy = busy - g_cpu_prev_busy[index];
                dtotal = total - g_cpu_prev_total[index];
                if (dtotal > 0) {
                    double raw = (double)dbusy * 100000.0 / (double)dtotal;
                    if (raw > 100000.0) { raw = 100000.0; }
                    pct = (uint32_t)(raw + 0.5);
                }
            }
        }
        g_cpu_usage_x1000[index] = pct;
        g_cpu_prev_busy[index] = busy;
        g_cpu_prev_total[index] = total;
        sum_busy_delta += dbusy;
        sum_total_delta += dtotal;
        if (index + 1 > count) { count = (int32_t)(index + 1); }
        char path[256];
        uint64_t khz = 0;
        snprintf(path, sizeof(path), "/sys/devices/system/cpu/cpu%ld/cpufreq/scaling_cur_freq", index);
        if (read_u64_file(path, &khz) == 0 && khz > 0) {
            g_cpu_freq_mhz[index] = (uint32_t)(khz / 1000u);
        } else {
            snprintf(path, sizeof(path), "/sys/devices/system/cpu/cpu%ld/cpufreq/cpuinfo_cur_freq", index);
            if (read_u64_file(path, &khz) == 0 && khz > 0) {
                g_cpu_freq_mhz[index] = (uint32_t)(khz / 1000u);
            }
        }
        if (g_cpu_freq_mhz[index] == 0) { need_cpuinfo = 1; }
    }
    if (g_cpu_primed && sum_total_delta > 0) {
        double raw = (double)sum_busy_delta * 100000.0 / (double)sum_total_delta;
        if (raw > 100000.0) { raw = 100000.0; }
        g_cpu_total_x1000 = (uint32_t)(raw + 0.5);
    } else {
        g_cpu_total_x1000 = 0;
    }
    if (need_cpuinfo) { read_cpuinfo_freqs(); }
    g_cpu_count = count;
    g_cpu_primed = 1;
    return g_cpu_count;
}

uint32_t ks_cpu_usage_x1000(int32_t index) {
    if (index < 0 || index >= g_cpu_count) { return 0; }
    return g_cpu_usage_x1000[index];
}

uint32_t ks_cpu_total_x1000(void) { return g_cpu_total_x1000; }

uint32_t ks_cpu_freq_mhz(int32_t index) {
    if (index < 0 || index >= KS_MAX_CPU) { return 0; }
    return g_cpu_freq_mhz[index];
}

/* ---- Processes --------------------------------------------------------- */

#define KS_MAX_PROCS 2048
typedef struct {
    pid_t pid;
    uint64_t starttime;
    uint64_t cpu_ticks;
    uint64_t mem;
    uint32_t cpu_x100;
    char name[64];
} KsProcRow;

static KsProcRow g_procs[KS_MAX_PROCS];
static KsProcRow g_prev_procs[KS_MAX_PROCS];
static int32_t g_proc_count = 0;
static int32_t g_prev_proc_count = 0;
static uint64_t g_proc_last_ms = 0;

static uint64_t mono_ms(void) {
    struct timespec ts;
    if (clock_gettime(CLOCK_MONOTONIC, &ts) != 0) { return 0; }
    return (uint64_t)ts.tv_sec * 1000u + (uint64_t)ts.tv_nsec / 1000000u;
}

int32_t ks_proc_refresh(void) {
    uint64_t now = mono_ms();
    uint64_t elapsed_ms = g_proc_last_ms != 0 && now > g_proc_last_ms ? now - g_proc_last_ms : 0;
    long hz_raw = sysconf(_SC_CLK_TCK);
    double hz = hz_raw > 0 ? (double)hz_raw : 100.0;
    long ncpu_raw = sysconf(_SC_NPROCESSORS_ONLN);
    double ncpu = ncpu_raw > 0 ? (double)ncpu_raw : 1.0;
    long pagesize_raw = sysconf(_SC_PAGESIZE);
    uint64_t pagesize = pagesize_raw > 0 ? (uint64_t)pagesize_raw : 4096u;
    pid_t self = getpid();
    DIR *dir = opendir("/proc");
    if (dir == NULL) { return g_proc_count; }
    int32_t out = 0;
    struct dirent *ent;
    while ((ent = readdir(dir)) != NULL && out < KS_MAX_PROCS) {
        if (ent->d_name[0] < '0' || ent->d_name[0] > '9') { continue; }
        char *end = NULL;
        long pid_value = strtol(ent->d_name, &end, 10);
        if (end == ent->d_name || *end != '\0' || pid_value <= 0 || pid_value == self) { continue; }
        pid_t pid = (pid_t)pid_value;
        char path[64];
        char statbuf[2048];
        snprintf(path, sizeof(path), "/proc/%ld/stat", (long)pid);
        if (read_text_file(path, statbuf, sizeof(statbuf)) <= 0) { continue; }
        char *open_paren = strchr(statbuf, '(');
        char *close_paren = strrchr(statbuf, ')');
        if (open_paren == NULL || close_paren == NULL || close_paren <= open_paren) { continue; }
        size_t name_len = (size_t)(close_paren - open_paren - 1);
        if (name_len >= sizeof(g_procs[out].name)) { name_len = sizeof(g_procs[out].name) - 1; }
        memcpy(g_procs[out].name, open_paren + 1, name_len);
        g_procs[out].name[name_len] = '\0';
        char *cursor = close_paren + 1;
        while (*cursor == ' ' || *cursor == '\t') { cursor++; }
        while (*cursor != '\0' && *cursor != ' ' && *cursor != '\t') { cursor++; }
        unsigned long long fields[21] = {0};
        int nfields = 0;
        while (nfields < 21 && *cursor != '\0') {
            while (*cursor == ' ') { cursor++; }
            if (*cursor == '\0') { break; }
            char *next = NULL;
            fields[nfields] = strtoull(cursor, &next, 10);
            if (next == cursor) { break; }
            cursor = next;
            nfields++;
        }
        if (nfields < 21) { continue; }
        unsigned long long utime = fields[10];
        unsigned long long stime = fields[11];
        unsigned long long starttime = fields[18];
        long long rss_pages = (long long)fields[20];
        KsProcRow *row = &g_procs[out];
        row->pid = pid;
        row->starttime = (uint64_t)starttime;
        row->cpu_ticks = (uint64_t)utime + (uint64_t)stime;
        row->mem = rss_pages > 0 ? (uint64_t)rss_pages * pagesize : 0u;
        row->cpu_x100 = 0;
        if (elapsed_ms > 0) {
            for (int32_t j = 0; j < g_prev_proc_count; j++) {
                if (g_prev_procs[j].pid == pid && g_prev_procs[j].starttime == row->starttime) {
                    if (row->cpu_ticks >= g_prev_procs[j].cpu_ticks) {
                        double seconds = (double)elapsed_ms / 1000.0;
                        double pct = ((double)(row->cpu_ticks - g_prev_procs[j].cpu_ticks) / hz) /
                                     seconds * 100.0 / ncpu;
                        if (pct < 0.0) { pct = 0.0; }
                        if (pct > 100.0) { pct = 100.0; }
                        row->cpu_x100 = (uint32_t)(pct * 100.0 + 0.5);
                    }
                    break;
                }
            }
        }
        out++;
    }
    closedir(dir);
    for (int32_t i = 0; i < out; i++) {
        g_prev_procs[i] = g_procs[i];
    }
    g_prev_proc_count = out;
    g_proc_count = out;
    g_proc_last_ms = now;
    return out;
}

uint32_t ks_proc_pid(int32_t index) {
    if (index < 0 || index >= g_proc_count) { return 0; }
    return (uint32_t)g_procs[index].pid;
}

int32_t ks_proc_name(int32_t index, uint8_t *out, uint64_t cap) {
    if (index < 0 || index >= g_proc_count || out == NULL || cap == 0) { return -1; }
    size_t len = strnlen(g_procs[index].name, sizeof(g_procs[index].name));
    if ((uint64_t)len > cap) { len = (size_t)cap; }
    memcpy(out, g_procs[index].name, len);
    return (int32_t)len;
}

uint64_t ks_proc_mem(int32_t index) {
    if (index < 0 || index >= g_proc_count) { return 0; }
    return g_procs[index].mem;
}

uint32_t ks_proc_cpu_x100(int32_t index) {
    if (index < 0 || index >= g_proc_count) { return 0; }
    return g_procs[index].cpu_x100;
}

/* ---- Thermal pressure (derived in Blood from zones) --------------------- */

int32_t ks_thermal_pressure(void) { return -1; }

/* ---- Battery ----------------------------------------------------------- */

static int read_trim_path(const char *path, char *out, size_t cap) {
    char buf[256];
    if (read_text_file(path, buf, sizeof(buf)) <= 0) { return -1; }
    char *text = trim_text(buf);
    snprintf(out, cap, "%s", text);
    return 0;
}

int32_t ks_battery(int32_t kind) {
    int32_t percent = -1;
    int32_t charging = 0;
    int32_t plugged = 0;
    int32_t present = 0;
    DIR *dir = opendir("/sys/class/power_supply");
    if (dir == NULL) {
        if (kind == 0) { return -1; }
        if (kind == 3) { return 0; }
        return 0;
    }
    struct dirent *ent;
    while ((ent = readdir(dir)) != NULL) {
        const char *name = ent->d_name;
        if (name[0] == 'A' && name[1] != '\0') {
            char path[PATH_MAX];
            char value[64];
            snprintf(path, sizeof(path), "/sys/class/power_supply/%s/online", name);
            if (read_trim_path(path, value, sizeof(value)) == 0 && strcmp(value, "1") == 0) {
                plugged = 1;
            }
            continue;
        }
        if (strncmp(name, "BAT", 3) != 0 || name[3] == '\0') { continue; }
        present = 1;
        char path[PATH_MAX];
        char value[64];
        snprintf(path, sizeof(path), "/sys/class/power_supply/%s/capacity", name);
        if (read_trim_path(path, value, sizeof(value)) == 0) {
            char *end = NULL;
            long v = strtol(value, &end, 10);
            if (end != value && *end == '\0' && v >= 0 && v <= 100) {
                percent = (int32_t)v;
            }
        }
        snprintf(path, sizeof(path), "/sys/class/power_supply/%s/status", name);
        if (read_trim_path(path, value, sizeof(value)) == 0) {
            if (strcasecmp(value, "Charging") == 0) { charging = 1; }
            if (strcasecmp(value, "Charging") == 0 || strcasecmp(value, "Full") == 0) { plugged = 1; }
        }
    }
    closedir(dir);
    switch (kind) {
        case 0: return percent;
        case 1: return charging;
        case 2: return plugged;
        case 3: return present;
        default: return -1;
    }
}

/* ---- Unavailable macOS-only bits --------------------------------------- */

int32_t ks_keychain_get(const uint8_t *key, uint64_t key_len, uint8_t *out, uint64_t cap) {
    (void)key; (void)key_len; (void)out; (void)cap;
    return -3;
}

int32_t ks_keychain_set(const uint8_t *key, uint64_t key_len, const uint8_t *value, uint64_t value_len) {
    (void)key; (void)key_len; (void)value; (void)value_len;
    return -3;
}

int32_t ks_keychain_delete(const uint8_t *key, uint64_t key_len) {
    (void)key; (void)key_len;
    return -3;
}

uint64_t ks_gpu_cores(void) { return 0; }
int32_t ks_gpu_usage_x1000(void) { return -1; }
int32_t ks_power_init(void) { return -1; }
void ks_power_close(void) {}
int32_t ks_power_refresh(float smc_sys_w, float smc_ram_w) {
    (void)smc_sys_w; (void)smc_ram_w; return -1;
}
int32_t ks_power_available(void) { return 0; }
float ks_power_w(int32_t kind) { (void)kind; return -1.0f; }
uint32_t ks_power_freq_mhz(int32_t kind) { (void)kind; return 0; }
int32_t ks_power_cpu_usage_x1000(void) { return -1; }
int32_t ks_power_gpu_usage_x1000(void) { return -1; }
int32_t ks_power_tier_count(void) { return 0; }
uint32_t ks_power_tier_char(int32_t tier) { (void)tier; return 0; }
uint32_t ks_power_tier_freq_mhz(int32_t tier) { (void)tier; return 0; }
int32_t ks_power_tier_core_count(int32_t tier) { (void)tier; return 0; }
int32_t ks_power_tier_core_usage_x1000(int32_t tier, int32_t core) {
    (void)tier; (void)core; return -1;
}
uint32_t ks_power_tier_core_freq_mhz(int32_t tier, int32_t core) {
    (void)tier; (void)core; return 0;
}
int32_t ks_is_vm(void) { return 0; }
int32_t ks_is_mac(void) { return 0; }
int32_t ks_perflevel_count(void) { return 0; }
int32_t ks_perflevel_name(int32_t index, uint8_t *out, uint64_t cap) {
    (void)index; (void)out; (void)cap;
    return -1;
}
uint64_t ks_perflevel_cpus(int32_t index) { (void)index; return 0; }

/* ---- Menu bar, activation, notifications ------------------------------- */

int32_t ks_menubar_init(void) { return 0; }
void ks_menubar_destroy(void) {}
void ks_menubar_set_title(const uint8_t *ptr, uint64_t len, uint8_t r, uint8_t g, uint8_t b,
                          uint8_t a) {
    (void)ptr; (void)len; (void)r; (void)g; (void)b; (void)a;
}
void ks_menubar_set_icon(int32_t set, int32_t frame) { (void)set; (void)frame; }
static int32_t g_alerts_enabled = 1;
int32_t ks_menubar_alerts_enabled(void) { return g_alerts_enabled; }
int32_t ks_menubar_toggle_alerts(void) {
    g_alerts_enabled = g_alerts_enabled ? 0 : 1;
    return g_alerts_enabled;
}
int32_t ks_menubar_poll(void) { return 0; }
void ks_app_activate(void) {}

static int spawn_and_wait(const char *program, const char *arg1, const char *arg2, const char *arg3) {
    pid_t pid = fork();
    if (pid < 0) { return -1; }
    if (pid == 0) {
        int devnull = open("/dev/null", O_RDWR);
        if (devnull >= 0) {
            dup2(devnull, STDIN_FILENO);
            dup2(devnull, STDOUT_FILENO);
            dup2(devnull, STDERR_FILENO);
            close(devnull);
        }
        execlp(program, program, arg1, arg2, arg3, (char *)NULL);
        _exit(127);
    }
    int status = 0;
    while (waitpid(pid, &status, 0) < 0) {
        if (errno != EINTR) { return -1; }
    }
    return WIFEXITED(status) && WEXITSTATUS(status) == 0 ? 0 : -1;
}

int32_t ks_notify(const uint8_t *title, uint64_t title_len, const uint8_t *body, uint64_t body_len) {
    if (title == NULL || title_len == 0) { return -1; }
    char t[256];
    char b[1024];
    size_t tn = title_len < sizeof(t) - 1 ? (size_t)title_len : sizeof(t) - 1;
    memcpy(t, title, tn);
    t[tn] = '\0';
    size_t bn = 0;
    if (body != NULL && body_len > 0) {
        bn = body_len < sizeof(b) - 1 ? (size_t)body_len : sizeof(b) - 1;
        memcpy(b, body, bn);
    }
    b[bn] = '\0';
    return spawn_and_wait("notify-send", t, b, NULL);
}

int32_t ks_reveal_path(const uint8_t *path, uint64_t len) {
    if (path == NULL || len == 0 || len >= PATH_MAX) { return -1; }
    char value[PATH_MAX];
    memcpy(value, path, (size_t)len);
    value[len] = '\0';
    char dir[PATH_MAX];
    snprintf(dir, sizeof(dir), "%s", value);
    char *slash = strrchr(dir, '/');
    if (slash != NULL) {
        if (slash == dir) {
            dir[1] = '\0';
        } else {
            *slash = '\0';
        }
    } else {
        snprintf(dir, sizeof(dir), ".");
    }
    struct stat st;
    if (stat(dir, &st) != 0 || !S_ISDIR(st.st_mode)) {
        snprintf(dir, sizeof(dir), "/");
    }
    if (spawn_and_wait("xdg-open", dir, NULL, NULL) == 0) { return 0; }
    if (spawn_and_wait("gio", "open", dir, NULL) == 0) { return 0; }
    return -1;
}

/* ---- Freedesktop Trash and permission probes --------------------------- */

static int ks_mkdir_p(const char *path, mode_t mode) {
    char tmp[PATH_MAX];
    if (path == NULL || path[0] == '\0' || strlen(path) >= sizeof(tmp)) { return -1; }
    snprintf(tmp, sizeof(tmp), "%s", path);
    size_t len = strlen(tmp);
    while (len > 1 && tmp[len - 1] == '/') { tmp[--len] = '\0'; }
    for (char *p = tmp + 1; *p != '\0'; p++) {
        if (*p == '/') {
            *p = '\0';
            if (mkdir(tmp, mode) != 0 && errno != EEXIST) { return -1; }
            *p = '/';
        }
    }
    if (mkdir(tmp, mode) != 0 && errno != EEXIST) { return -1; }
    return 0;
}

static void ks_trash_root(char *out, size_t cap) {
    const char *data = getenv("XDG_DATA_HOME");
    if (data != NULL && data[0] == '/') {
        snprintf(out, cap, "%s/Trash", data);
        return;
    }
    const char *home = getenv("HOME");
    snprintf(out, cap, "%s/.local/share/Trash", (home != NULL && home[0] != '\0') ? home : "/");
}

static int ks_trash_encode_path(const char *path, char *out, size_t cap) {
    static const char hex[] = "0123456789ABCDEF";
    size_t used = 0;
    for (const unsigned char *p = (const unsigned char *)path; *p != '\0'; p++) {
        unsigned char c = *p;
        int plain = (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z') || (c >= '0' && c <= '9')
            || c == '-' || c == '_' || c == '.' || c == '~' || c == '/';
        if (plain) {
            if (used + 1 >= cap) { return -1; }
            out[used++] = (char)c;
        } else {
            if (used + 3 >= cap) { return -1; }
            out[used++] = '%';
            out[used++] = hex[c >> 4];
            out[used++] = hex[c & 15u];
        }
    }
    out[used] = '\0';
    return 0;
}

typedef struct {
    char path[PATH_MAX];
    int is_dir;
    dev_t dev;
    ino_t ino;
} ks_copied_entry;

typedef struct {
    ks_copied_entry *items;
    size_t len;
    size_t cap;
} ks_copy_log;

static int ks_copy_log_push(ks_copy_log *log, const char *path, const struct stat *st) {
    if (log->len == log->cap) {
        size_t next = log->cap == 0 ? 64 : log->cap * 2;
        ks_copied_entry *grown = realloc(log->items, next * sizeof(*grown));
        if (grown == NULL) { return -1; }
        log->items = grown;
        log->cap = next;
    }
    size_t n = strlen(path);
    if (n >= sizeof(log->items[0].path)) { return -1; }
    ks_copied_entry *entry = &log->items[log->len++];
    memcpy(entry->path, path, n + 1);
    entry->is_dir = S_ISDIR(st->st_mode) ? 1 : 0;
    entry->dev = st->st_dev;
    entry->ino = st->st_ino;
    return 0;
}

static int ks_copy_tree(const char *src, const char *dst, int depth, ks_copy_log *log) {
    if (depth > 64) { return -1; }
    struct stat st;
    if (lstat(src, &st) != 0) { return -1; }
    if (S_ISLNK(st.st_mode)) {
        char target[PATH_MAX];
        ssize_t n = readlink(src, target, sizeof(target) - 1);
        if (n < 0) { return -1; }
        target[n] = '\0';
        if (symlink(target, dst) != 0) { return -1; }
        return ks_copy_log_push(log, src, &st);
    }
    if (S_ISDIR(st.st_mode)) {
        if (mkdir(dst, st.st_mode & 07777) != 0) { return -1; }
        if (ks_copy_log_push(log, src, &st) != 0) { return -1; }
        DIR *dir = opendir(src);
        if (dir == NULL) { return -1; }
        struct dirent *ent;
        int failed = 0;
        while ((ent = readdir(dir)) != NULL) {
            if (strcmp(ent->d_name, ".") == 0 || strcmp(ent->d_name, "..") == 0) { continue; }
            char s_child[PATH_MAX];
            char d_child[PATH_MAX];
            int sn = snprintf(s_child, sizeof(s_child), "%s/%s", src, ent->d_name);
            int dn = snprintf(d_child, sizeof(d_child), "%s/%s", dst, ent->d_name);
            if (sn <= 0 || dn <= 0 || (size_t)sn >= sizeof(s_child) || (size_t)dn >= sizeof(d_child)) {
                failed = 1;
                break;
            }
            if (ks_copy_tree(s_child, d_child, depth + 1, log) != 0) {
                failed = 1;
                break;
            }
        }
        closedir(dir);
        return failed ? -1 : 0;
    }
    if (!S_ISREG(st.st_mode)) { return -1; }
    int in = open(src, O_RDONLY | O_CLOEXEC | O_NOFOLLOW);
    if (in < 0) { return -1; }
    int out = open(dst, O_WRONLY | O_CREAT | O_EXCL | O_CLOEXEC, st.st_mode & 07777);
    if (out < 0) {
        close(in);
        return -1;
    }
    char buf[65536];
    int failed = 0;
    for (;;) {
        ssize_t n = read(in, buf, sizeof(buf));
        if (n < 0) {
            if (errno == EINTR) { continue; }
            failed = 1;
            break;
        }
        if (n == 0) { break; }
        ssize_t at = 0;
        while (at < n) {
            ssize_t w = write(out, buf + at, (size_t)(n - at));
            if (w < 0) {
                if (errno == EINTR) { continue; }
                failed = 1;
                break;
            }
            at += w;
        }
        if (failed) { break; }
    }
    close(in);
    if (close(out) != 0) { failed = 1; }
    if (failed) { return -1; }
    return ks_copy_log_push(log, src, &st);
}

static int ks_remove_copied(const ks_copy_log *log) {
    int failed = 0;
    size_t i = log->len;
    while (i > 0) {
        i--;
        const ks_copied_entry *entry = &log->items[i];
        struct stat st;
        if (lstat(entry->path, &st) != 0) {
            if (errno == ENOENT) { continue; }
            failed = 1;
            continue;
        }
        if (st.st_dev != entry->dev || st.st_ino != entry->ino
            || ((S_ISDIR(st.st_mode) != 0) != (entry->is_dir != 0))) {
            failed = 1;
            continue;
        }
        if (entry->is_dir) {
            if (rmdir(entry->path) != 0) { failed = 1; }
        } else if (unlink(entry->path) != 0) {
            failed = 1;
        }
    }
    return failed ? -1 : 0;
}

static int ks_remove_tree(const char *path, int depth) {
    if (depth > 64) { return -1; }
    struct stat st;
    if (lstat(path, &st) != 0) { return -1; }
    if (!S_ISDIR(st.st_mode) || S_ISLNK(st.st_mode)) {
        return unlink(path) == 0 ? 0 : -1;
    }
    DIR *dir = opendir(path);
    if (dir == NULL) { return -1; }
    struct dirent *ent;
    int failed = 0;
    while ((ent = readdir(dir)) != NULL) {
        if (strcmp(ent->d_name, ".") == 0 || strcmp(ent->d_name, "..") == 0) { continue; }
        char child[PATH_MAX];
        int n = snprintf(child, sizeof(child), "%s/%s", path, ent->d_name);
        if (n <= 0 || (size_t)n >= sizeof(child) || ks_remove_tree(child, depth + 1) != 0) {
            failed = 1;
            break;
        }
    }
    closedir(dir);
    if (failed) { return -1; }
    return rmdir(path) == 0 ? 0 : -1;
}

int32_t ks_trash_path_out(const uint8_t *path, uint64_t len, uint8_t *out, uint64_t cap) {
    if (path == NULL || len == 0 || len >= PATH_MAX) { return -1; }
    char original[PATH_MAX];
    memcpy(original, path, (size_t)len);
    original[len] = '\0';
    if (original[0] != '/' || strstr(original, "/../") != NULL || strcmp(original, "/") == 0) { return -1; }
    struct stat st;
    if (lstat(original, &st) != 0) { return -1; }
    char root[PATH_MAX];
    ks_trash_root(root, sizeof(root));
    char files_dir[PATH_MAX];
    char info_dir[PATH_MAX];
    if (snprintf(files_dir, sizeof(files_dir), "%s/files", root) >= (int)sizeof(files_dir)) { return -1; }
    if (snprintf(info_dir, sizeof(info_dir), "%s/info", root) >= (int)sizeof(info_dir)) { return -1; }
    if (ks_mkdir_p(root, 0700) != 0 || ks_mkdir_p(files_dir, 0700) != 0 || ks_mkdir_p(info_dir, 0700) != 0) {
        return -1;
    }
    const char *base = strrchr(original, '/');
    base = base != NULL ? base + 1 : original;
    if (base[0] == '\0') { return -1; }
    char encoded[PATH_MAX * 3];
    if (ks_trash_encode_path(original, encoded, sizeof(encoded)) != 0) { return -1; }
    char date[64];
    time_t now = time(NULL);
    struct tm tmv;
    if (localtime_r(&now, &tmv) == NULL) { memset(&tmv, 0, sizeof(tmv)); }
    strftime(date, sizeof(date), "%Y-%m-%dT%H:%M:%S", &tmv);
    char files_path[PATH_MAX];
    char info_path[PATH_MAX];
    int chosen = 0;
    for (int attempt = 0; attempt < 10000; attempt++) {
        char name[PATH_MAX];
        int n = 0;
        if (attempt == 0) {
            n = snprintf(name, sizeof(name), "%s", base);
        } else {
            n = snprintf(name, sizeof(name), "%s.%d", base, attempt + 1);
        }
        if (n <= 0 || (size_t)n >= sizeof(name)) { return -1; }
        int fn = snprintf(files_path, sizeof(files_path), "%s/%s", files_dir, name);
        int in = snprintf(info_path, sizeof(info_path), "%s/%s.trashinfo", info_dir, name);
        if (fn <= 0 || in <= 0 || (size_t)fn >= sizeof(files_path) || (size_t)in >= sizeof(info_path)) { return -1; }
        struct stat existing;
        if (lstat(files_path, &existing) == 0) { continue; }
        if (lstat(info_path, &existing) == 0) { continue; }
        int fd = open(info_path, O_WRONLY | O_CREAT | O_EXCL | O_CLOEXEC, 0600);
        if (fd < 0) {
            if (errno == EEXIST) { continue; }
            return -1;
        }
        char payload[PATH_MAX * 3 + 128];
        int pn = snprintf(payload, sizeof(payload), "[Trash Info]\nPath=%s\nDeletionDate=%s\n", encoded, date);
        ssize_t written = pn > 0 ? write(fd, payload, (size_t)pn) : -1;
        int close_ok = close(fd) == 0;
        if (written != pn || !close_ok) {
            unlink(info_path);
            return -1;
        }
        chosen = 1;
        break;
    }
    if (!chosen) { return -1; }
    int moved = 0;
    if (rename(original, files_path) == 0) {
        moved = 1;
    } else if (errno == EXDEV) {
        ks_copy_log log = { NULL, 0, 0 };
        if (ks_copy_tree(original, files_path, 0, &log) == 0) {
            if (ks_remove_copied(&log) == 0) {
                moved = 1;
            } else {
                free(log.items);
                return -1;
            }
        } else {
            (void)ks_remove_tree(files_path, 0);
        }
        free(log.items);
    }
    if (!moved) {
        unlink(info_path);
        return -1;
    }
    if (out != NULL && cap > 0) {
        size_t n = strlen(files_path);
        if (n >= (size_t)cap) { return -1; }
        memcpy(out, files_path, n);
        return (int32_t)n;
    }
    return 0;
}

int32_t ks_trash_path(const uint8_t *path, uint64_t len) {
    return ks_trash_path_out(path, len, NULL, 0u);
}

int32_t ks_has_full_disk_access(const uint8_t *home, uint64_t len) {
    (void)home;
    (void)len;
    return 1;
}

int32_t ks_dir_readable(const uint8_t *path, uint64_t len) {
    if (path == NULL || len == 0 || len >= PATH_MAX) { return -1; }
    char value[PATH_MAX];
    memcpy(value, path, (size_t)len);
    value[len] = '\0';
    DIR *dir = opendir(value);
    if (dir != NULL) {
        closedir(dir);
        return 1;
    }
    return (errno == EACCES || errno == EPERM) ? 0 : -1;
}

static int ks_owned_walk(const char *path, int depth) {
    if (depth > 64) { return 0; }
    struct stat st;
    if (lstat(path, &st) != 0) { return 0; }
    if (S_ISLNK(st.st_mode)) { return 1; }
    if (st.st_uid != getuid()) { return 0; }
    if (S_ISDIR(st.st_mode)) {
        DIR *dir = opendir(path);
        if (dir == NULL) { return 1; }
        struct dirent *ent;
        int ok = 1;
        while ((ent = readdir(dir)) != NULL) {
            if (strcmp(ent->d_name, ".") == 0 || strcmp(ent->d_name, "..") == 0) { continue; }
            char child[PATH_MAX];
            int n = snprintf(child, sizeof(child), "%s/%s", path, ent->d_name);
            if (n <= 0 || (size_t)n >= sizeof(child) || ks_owned_walk(child, depth + 1) == 0) {
                ok = 0;
                break;
            }
        }
        closedir(dir);
        return ok;
    }
    return 1;
}

int32_t ks_temp_owned(const uint8_t *path, uint64_t len) {
    if (path == NULL || len == 0 || len >= PATH_MAX) { return 0; }
    char value[PATH_MAX];
    memcpy(value, path, (size_t)len);
    value[len] = '\0';
    return ks_owned_walk(value, 0);
}

static int ks_try_helper(const char *candidate, uint8_t *out, uint64_t cap) {
    if (candidate == NULL || candidate[0] == '\0') { return -1; }
    struct stat st;
    if (lstat(candidate, &st) != 0 || !S_ISREG(st.st_mode) || access(candidate, X_OK) != 0) { return -1; }
    if (st.st_uid != 0 && st.st_uid != geteuid()) { return -1; }
    if ((st.st_mode & (S_IWGRP | S_IWOTH)) != 0) { return -1; }
    size_t n = strlen(candidate);
    if (out != NULL && cap > 0) {
        if (n >= (size_t)cap) { return -1; }
        memcpy(out, candidate, n);
    }
    return (int32_t)n;
}

int32_t ks_ai_helper_path(uint8_t *out, uint64_t cap) {
    const char *override = getenv("KITSARA_AI_HELPER");
    if (override != NULL && override[0] != '\0') {
        return ks_try_helper(override, out, cap);
    }
    char exe[PATH_MAX];
    ssize_t n = readlink("/proc/self/exe", exe, sizeof(exe) - 1);
    if (n > 0) {
        exe[n] = '\0';
        char *slash = strrchr(exe, '/');
        if (slash != NULL) {
            *slash = '\0';
            const char *suffixes[] = {
                "/resources/ai/kitsara-ai",
                "/ai/kitsara-ai",
                "/kitsara-ai",
            };
            for (size_t i = 0; i < sizeof(suffixes) / sizeof(suffixes[0]); i++) {
                char cand[PATH_MAX];
                int cn = snprintf(cand, sizeof(cand), "%s%s", exe, suffixes[i]);
                if (cn > 0 && (size_t)cn < sizeof(cand)) {
                    int rc = ks_try_helper(cand, out, cap);
                    if (rc >= 0) { return rc; }
                }
            }
        }
    }
    const char *dev = getenv("KITSARA_AI_DEV");
    if (dev != NULL && strcmp(dev, "1") == 0) {
        const char *relative[] = {
            "src-tauri/resources/ai/kitsara-ai",
            "../src-tauri/resources/ai/kitsara-ai",
            "blood/../src-tauri/resources/ai/kitsara-ai",
        };
        for (size_t i = 0; i < sizeof(relative) / sizeof(relative[0]); i++) {
            int rc = ks_try_helper(relative[i], out, cap);
            if (rc >= 0) { return rc; }
        }
    }
    return -1;
}

int32_t ks_open_privacy_settings(void) {
    return -2;
}

int32_t ks_open_trash(const uint8_t *path, uint64_t len) {
    if (path == NULL || len == 0 || len >= PATH_MAX) { return -1; }
    char value[PATH_MAX];
    memcpy(value, path, (size_t)len);
    value[len] = '\0';
    if (spawn_and_wait("xdg-open", value, NULL, NULL) == 0) { return 0; }
    if (spawn_and_wait("gio", "open", value, NULL) == 0) { return 0; }
    return -1;
}

uint64_t ks_disk_total(void) {
    struct statvfs st;
    if (statvfs("/", &st) != 0) { return 0; }
    return (uint64_t)st.f_blocks * (uint64_t)st.f_frsize;
}
uint64_t ks_disk_free(void) {
    struct statvfs st;
    if (statvfs("/", &st) != 0) { return 0; }
    return (uint64_t)st.f_bavail * (uint64_t)st.f_frsize;
}

static uint64_t g_ks_dir_seen = 0;
static uint64_t g_ks_dir_limit = 200000u;
static int32_t g_ks_dir_exhausted = 0;
static uint64_t g_ks_dir_started_ms = 0;
static uint64_t g_ks_dir_time_budget_ms = 1500u;

static uint64_t ks_dir_now_ms(void) {
    struct timespec ts;
    if (clock_gettime(CLOCK_MONOTONIC, &ts) != 0) { return 0; }
    return (uint64_t)ts.tv_sec * 1000u + (uint64_t)ts.tv_nsec / 1000000u;
}

static int ks_dir_stopped(void) {
    if (g_ks_dir_seen >= g_ks_dir_limit) { g_ks_dir_exhausted = 1; return 1; }
    if (g_ks_dir_time_budget_ms > 0u && ks_dir_now_ms() - g_ks_dir_started_ms >= g_ks_dir_time_budget_ms) {
        g_ks_dir_exhausted = 1;
        return 1;
    }
    return 0;
}

static void ks_size_walk(const char *dir, uint64_t *total, uint64_t *seen, uint64_t max_entries, int depth) {
    if (depth > 64 || *seen >= max_entries || ks_dir_stopped()) { return; }
    DIR *d = opendir(dir);
    if (d == NULL) { return; }
    struct dirent *ent;
    while ((ent = readdir(d)) != NULL && *seen < max_entries && !ks_dir_stopped()) {
        if (strcmp(ent->d_name, ".") == 0 || strcmp(ent->d_name, "..") == 0) { continue; }
        char child[PATH_MAX];
        int n = snprintf(child, sizeof(child), "%s/%s", dir, ent->d_name);
        if (n <= 0 || (size_t)n >= sizeof(child)) { continue; }
        struct stat st;
        if (lstat(child, &st) != 0) { continue; }
        (*seen)++;
        g_ks_dir_seen++;
        if (S_ISDIR(st.st_mode)) { ks_size_walk(child, total, seen, max_entries, depth + 1); }
        else if (S_ISREG(st.st_mode)) { *total += (uint64_t)st.st_size; }
    }
    closedir(d);
}

void ks_dir_reset(uint64_t limit) {
    g_ks_dir_seen = 0;
    g_ks_dir_limit = limit == 0u ? 200000u : limit;
    g_ks_dir_exhausted = 0;
    g_ks_dir_started_ms = ks_dir_now_ms();
}

void ks_dir_set_time_budget(uint64_t ms) { g_ks_dir_time_budget_ms = ms; }

int32_t ks_dir_exhausted(void) { return g_ks_dir_exhausted; }

uint64_t ks_dir_size(const uint8_t *path, uint64_t len, uint64_t max_entries) {
    if (path == NULL || len == 0 || len >= PATH_MAX) { return 0; }
    char root[PATH_MAX];
    memcpy(root, path, (size_t)len);
    root[len] = '\0';
    if (g_ks_dir_started_ms == 0u) { g_ks_dir_started_ms = ks_dir_now_ms(); }
    if (ks_dir_stopped()) { return 0; }
    uint64_t remaining = g_ks_dir_limit - g_ks_dir_seen;
    uint64_t cap = max_entries == 0u ? remaining : (max_entries < remaining ? max_entries : remaining);
    if (cap == 0u) { g_ks_dir_exhausted = 1; return 0; }
    uint64_t total = 0;
    uint64_t local = 0;
    ks_size_walk(root, &total, &local, cap, 0);
    if (local >= cap) { g_ks_dir_exhausted = 1; }
    return total;
}
