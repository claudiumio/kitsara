#import <AppKit/AppKit.h>
#import <Foundation/Foundation.h>
#import <IOKit/IOKitLib.h>
#import <mach-o/dyld.h>
#import <IOKit/ps/IOPowerSources.h>
#import <IOKit/ps/IOPSKeys.h>
#import <Security/Security.h>
#include <ctype.h>
#include <dirent.h>
#include <dlfcn.h>
#include <math.h>
#include <fcntl.h>
#include <limits.h>
#include <libproc.h>
#include <mach/mach.h>
#include <mach/mach_time.h>
#include <mach/processor_info.h>
#include <sys/attr.h>
#include <sys/mount.h>
#include <sys/vnode.h>
#include <sys/stat.h>
#include <unistd.h>
#include <time.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/sysctl.h>

#include "kitsara_ffi.h"
#include "tray_icons.h"

/* AppleSMC protocol, matching the layout the firmware expects. */
typedef struct {
    uint8_t major;
    uint8_t minor;
    uint8_t build;
    uint8_t reserved;
    uint16_t release;
} KeyDataVer;

typedef struct {
    uint16_t version;
    uint16_t length;
    uint32_t cpu_p_limit;
    uint32_t gpu_p_limit;
    uint32_t mem_p_limit;
} PLimitData;

typedef struct {
    uint32_t data_size;
    uint32_t data_type;
    uint8_t data_attributes;
} KeyInfo;

typedef struct {
    uint32_t key;
    KeyDataVer vers;
    PLimitData p_limit_data;
    KeyInfo key_info;
    uint8_t result;
    uint8_t status;
    uint8_t data8;
    uint32_t data32;
    uint8_t bytes[32];
} KeyData;

_Static_assert(sizeof(KeyData) == 80, "KeyData must match the SMC ABI");

#define KS_MAX_SMC 4
#define KS_KEY_CACHE 1024

typedef struct {
    uint32_t key;
    KeyInfo info;
} CacheEntry;

typedef struct {
    io_connect_t conn;
    CacheEntry cache[KS_KEY_CACHE];
    uint32_t cache_len;
} SmcSlot;

static SmcSlot g_smc[KS_MAX_SMC];

static uint32_t fourcc(const char c0, const char c1, const char c2, const char c3) {
    return ((uint32_t)(uint8_t)c0 << 24) | ((uint32_t)(uint8_t)c1 << 16) |
           ((uint32_t)(uint8_t)c2 << 8) | (uint32_t)(uint8_t)c3;
}

static int smc_call(SmcSlot *slot, const KeyData *in, KeyData *out) {
    size_t out_size = sizeof(KeyData);
    memset(out, 0, sizeof(*out));
    kern_return_t kr =
        IOConnectCallStructMethod(slot->conn, 2, in, sizeof(KeyData), out, &out_size);
    if (kr != KERN_SUCCESS) {
        return -1;
    }
    if (out->result == 132) {
        return -2;
    }
    if (out->result != 0) {
        return -3;
    }
    return 0;
}

static int smc_key_info(SmcSlot *slot, uint32_t key, KeyInfo *out) {
    for (uint32_t i = 0; i < slot->cache_len; i++) {
        if (slot->cache[i].key == key) {
            *out = slot->cache[i].info;
            return 0;
        }
    }
    KeyData in;
    memset(&in, 0, sizeof(in));
    in.key = key;
    in.data8 = 9;
    KeyData oval;
    int rc = smc_call(slot, &in, &oval);
    if (rc != 0) {
        return rc;
    }
    *out = oval.key_info;
    if (slot->cache_len < KS_KEY_CACHE) {
        slot->cache[slot->cache_len].key = key;
        slot->cache[slot->cache_len].info = oval.key_info;
        slot->cache_len++;
    }
    return 0;
}

int32_t ks_smc_open(void) {
    for (int32_t i = 0; i < KS_MAX_SMC; i++) {
        if (g_smc[i].conn != 0) {
            continue;
        }
        CFMutableDictionaryRef matching = IOServiceMatching("AppleSMC");
        if (matching == NULL) {
            return 0;
        }
        io_iterator_t iter = 0;
        if (IOServiceGetMatchingServices(kIOMainPortDefault, matching, &iter) != KERN_SUCCESS) {
            return 0;
        }
        io_connect_t conn = 0;
        io_service_t service = 0;
        while ((service = IOIteratorNext(iter)) != 0) {
            io_name_t name;
            if (IORegistryEntryGetName(service, name) == KERN_SUCCESS &&
                strcmp(name, "AppleSMCKeysEndpoint") == 0) {
                if (IOServiceOpen(service, mach_task_self(), 0, &conn) != KERN_SUCCESS) {
                    conn = 0;
                }
            }
            IOObjectRelease(service);
            if (conn != 0) {
                break;
            }
        }
        IOObjectRelease(iter);
        if (conn == 0) {
            return 0;
        }
        memset(&g_smc[i], 0, sizeof(g_smc[i]));
        g_smc[i].conn = conn;
        return i + 1;
    }
    return 0;
}

void ks_smc_close(int32_t handle) {
    if (handle <= 0 || handle > KS_MAX_SMC) {
        return;
    }
    SmcSlot *slot = &g_smc[handle - 1];
    if (slot->conn != 0) {
        IOServiceClose(slot->conn);
    }
    memset(slot, 0, sizeof(*slot));
}

int32_t ks_smc_key_count(int32_t handle) {
    if (handle <= 0 || handle > KS_MAX_SMC) {
        return -1;
    }
    SmcSlot *slot = &g_smc[handle - 1];
    if (slot->conn == 0) {
        return -1;
    }
    KeyInfo info;
    uint32_t key = fourcc('#', 'K', 'E', 'Y');
    if (smc_key_info(slot, key, &info) != 0) {
        return -1;
    }
    KeyData in;
    memset(&in, 0, sizeof(in));
    in.key = key;
    in.key_info = info;
    in.data8 = 5;
    KeyData oval;
    if (smc_call(slot, &in, &oval) != 0 || info.data_size < 4) {
        return -1;
    }
    uint32_t count = ((uint32_t)oval.bytes[0] << 24) | ((uint32_t)oval.bytes[1] << 16) |
                     ((uint32_t)oval.bytes[2] << 8) | (uint32_t)oval.bytes[3];
    return (int32_t)count;
}

uint32_t ks_smc_key_by_index(int32_t handle, uint32_t index) {
    if (handle <= 0 || handle > KS_MAX_SMC) {
        return 0;
    }
    SmcSlot *slot = &g_smc[handle - 1];
    if (slot->conn == 0) {
        return 0;
    }
    KeyData in;
    memset(&in, 0, sizeof(in));
    in.data32 = index;
    in.data8 = 8;
    KeyData oval;
    if (smc_call(slot, &in, &oval) != 0) {
        return 0;
    }
    return oval.key;
}

uint64_t ks_smc_key_info(int32_t handle, uint32_t key) {
    if (handle <= 0 || handle > KS_MAX_SMC) {
        return 0;
    }
    SmcSlot *slot = &g_smc[handle - 1];
    if (slot->conn == 0) {
        return 0;
    }
    KeyInfo info;
    if (smc_key_info(slot, key, &info) != 0) {
        return 0;
    }
    return ((uint64_t)info.data_type << 32) | (uint64_t)info.data_size;
}

int32_t ks_smc_read(int32_t handle, uint32_t key, uint8_t *out, uint64_t cap) {
    if (handle <= 0 || handle > KS_MAX_SMC || out == NULL) {
        return -1;
    }
    SmcSlot *slot = &g_smc[handle - 1];
    if (slot->conn == 0) {
        return -1;
    }
    KeyInfo info;
    if (smc_key_info(slot, key, &info) != 0) {
        return -1;
    }
    if (info.data_size > 32) {
        return -1;
    }
    KeyData in;
    memset(&in, 0, sizeof(in));
    in.key = key;
    in.key_info = info;
    in.data8 = 5;
    KeyData oval;
    if (smc_call(slot, &in, &oval) != 0) {
        return -1;
    }
    uint64_t n = info.data_size;
    if (n > cap) {
        n = cap;
    }
    memcpy(out, oval.bytes, (size_t)n);
    return (int32_t)n;
}

static int sysctl_str(const char *name, uint8_t *out, uint64_t cap) {
    size_t len = 0;
    if (sysctlbyname(name, NULL, &len, NULL, 0) != 0 || len == 0) {
        return -1;
    }
    if (len > cap) {
        len = (size_t)cap;
    }
    if (sysctlbyname(name, out, &len, NULL, 0) != 0) {
        return -1;
    }
    return (int32_t)len;
}

int32_t ks_sys_info(int32_t kind, uint8_t *out, uint64_t cap) {
    switch (kind) {
        case 0:
            return sysctl_str("machdep.cpu.brand_string", out, cap);
        case 1:
            return sysctl_str("hw.model", out, cap);
        default:
            return -1;
    }
}

static uint64_t sysctl_u64(const char *name) {
    uint64_t v = 0;
    size_t len = sizeof(v);
    if (sysctlbyname(name, &v, &len, NULL, 0) != 0) {
        return 0;
    }
    return v;
}

uint64_t ks_sys_u64(int32_t kind) {
    int v = 0;
    size_t len = sizeof(v);
    switch (kind) {
        case 0:
            return sysctl_u64("hw.memsize");
        case 1:
            if (sysctlbyname("hw.logicalcpu", &v, &len, NULL, 0) == 0) return (uint64_t)v;
            return 0;
        case 2:
            if (sysctlbyname("hw.physicalcpu", &v, &len, NULL, 0) == 0) return (uint64_t)v;
            return 0;
        case 3:
            if (sysctlbyname("hw.perflevel0.physicalcpu", &v, &len, NULL, 0) == 0) return (uint64_t)v;
            return 0;
        case 4:
            if (sysctlbyname("hw.perflevel1.physicalcpu", &v, &len, NULL, 0) == 0) return (uint64_t)v;
            return 0;
        default:
            return 0;
    }
}

/* ---- Menu bar item ---- */

@interface KitsaraBar : NSObject
@property(nonatomic, strong) NSStatusItem *item;
@property(nonatomic, strong) NSMenu *menu;
@property(nonatomic, strong) NSMenuItem *alertsItem;
@property(nonatomic, assign) int32_t pending;
@property(nonatomic, assign) BOOL alertsEnabled;
- (void)clicked:(id)sender;
- (void)menuChosen:(id)sender;
@end

@implementation KitsaraBar
- (void)clicked:(id)sender {
    (void)sender;
    NSEvent *ev = [NSApp currentEvent];
    bool wants_menu = false;
    if (ev != nil) {
        if (ev.type == NSEventTypeRightMouseDown || ev.type == NSEventTypeRightMouseUp) {
            wants_menu = true;
        } else if (ev.type == NSEventTypeLeftMouseDown &&
                   (ev.modifierFlags & NSEventModifierFlagControl) != 0) {
            wants_menu = true;
        }
    }
    if (wants_menu && self.menu != nil) {
        [self.menu popUpMenuPositioningItem:nil atLocation:[NSEvent mouseLocation] inView:nil];
    } else {
        self.pending = 1;
    }
}
- (void)toggleAlerts {
    self.alertsEnabled = !self.alertsEnabled;
    self.alertsItem.state = self.alertsEnabled ? NSControlStateValueOn : NSControlStateValueOff;
}
- (void)menuChosen:(id)sender {
    NSMenuItem *it = (NSMenuItem *)sender;
    if (it.tag == 2) {
        self.pending = 2;
    } else if (it.tag == 3) {
        self.pending = 3;
    } else if (it.tag == 4) {
        self.pending = 4;
    } else if (it.tag == 5) {
        [self toggleAlerts];
        self.pending = 5;
    } else {
        self.pending = 1;
    }
}
@end

static KitsaraBar *g_bar = nil;

int32_t ks_menubar_init(void) {
    if (![NSThread isMainThread]) {
        return -1;
    }
    if (g_bar != nil) {
        return 1;
    }
    KitsaraBar *bar = [[KitsaraBar alloc] init];
    NSStatusBar *sysbar = [NSStatusBar systemStatusBar];
    NSStatusItem *item = [sysbar statusItemWithLength:NSVariableStatusItemLength];
    if (item == nil) {
        return 0;
    }
    item.visible = YES;
    NSStatusBarButton *button = item.button;
    if (button != nil) {
        button.title = @"Kitsara";
        button.font = [NSFont systemFontOfSize:12 weight:NSFontWeightSemibold];
        button.imagePosition = NSImageLeft;
        button.imageScaling = NSImageScaleProportionallyDown;
        button.target = bar;
        button.action = @selector(clicked:);
        [button sendActionOn:(NSEventMaskLeftMouseUp | NSEventMaskRightMouseUp)];
    }
    NSMenu *menu = [[NSMenu alloc] initWithTitle:@"Kitsara"];
    menu.autoenablesItems = NO;
    NSMenuItem *temp_item = [[NSMenuItem alloc] initWithTitle:@"Kitsara"
                                                       action:nil
                                                keyEquivalent:@""];
    temp_item.enabled = NO;
    [menu addItem:temp_item];
    [menu addItem:[NSMenuItem separatorItem]];
    NSMenuItem *open_item = [[NSMenuItem alloc] initWithTitle:@"Open Kitsara"
                                                       action:@selector(menuChosen:)
                                                keyEquivalent:@""];
    open_item.target = bar;
    open_item.tag = 3;
    [menu addItem:open_item];
    NSMenuItem *storage_item = [[NSMenuItem alloc] initWithTitle:@"Free up space…"
                                                          action:@selector(menuChosen:)
                                                   keyEquivalent:@""];
    storage_item.target = bar;
    storage_item.tag = 4;
    [menu addItem:storage_item];
    [menu addItem:[NSMenuItem separatorItem]];
    NSMenuItem *alerts_item = [[NSMenuItem alloc] initWithTitle:@"Critical alerts"
                                                         action:@selector(menuChosen:)
                                                  keyEquivalent:@""];
    alerts_item.target = bar;
    alerts_item.tag = 5;
    alerts_item.state = NSControlStateValueOn;
    [menu addItem:alerts_item];
    [menu addItem:[NSMenuItem separatorItem]];
    NSMenuItem *quit_item = [[NSMenuItem alloc] initWithTitle:@"Quit Kitsara"
                                                      action:@selector(menuChosen:)
                                               keyEquivalent:@"q"];
    quit_item.target = bar;
    quit_item.tag = 2;
    [menu addItem:quit_item];
    bar.item = item;
    bar.menu = menu;
    bar.alertsItem = alerts_item;
    bar.alertsEnabled = YES;
    bar.pending = 0;
    g_bar = bar;
    return 1;
}

void ks_menubar_destroy(void) {
    if (g_bar == nil) {
        return;
    }
    [[NSStatusBar systemStatusBar] removeStatusItem:g_bar.item];
    g_bar = nil;
}

void ks_menubar_set_title(const uint8_t *ptr, uint64_t len, uint8_t r, uint8_t g, uint8_t b,
                          uint8_t a) {
    if (g_bar == nil || g_bar.item == nil || g_bar.item.button == nil) {
        return;
    }
    NSString *text = [[NSString alloc] initWithBytes:ptr
                                              length:(NSUInteger)len
                                            encoding:NSUTF8StringEncoding];
    if (text == nil) {
        return;
    }
    NSColor *color = [NSColor labelColor];
    if (a != 0) {
        color = [NSColor colorWithSRGBRed:(CGFloat)r / 255.0
                                    green:(CGFloat)g / 255.0
                                     blue:(CGFloat)b / 255.0
                                    alpha:(CGFloat)a / 255.0];
    }
    NSDictionary<NSAttributedStringKey, id> *attrs = @{
        NSFontAttributeName : [NSFont systemFontOfSize:12 weight:NSFontWeightSemibold],
        NSForegroundColorAttributeName : color,
    };
    g_bar.item.button.attributedTitle =
        [[NSAttributedString alloc] initWithString:text attributes:attrs];
}

static const unsigned char *ks_tray_bytes(int32_t set, int32_t frame) {
    if (set < 0) {
        return KS_TRAY_APP;
    }
    if (set == 100) {
        return KS_TRAY_NORMAL_0;
    }
    if (set == 0) {
        static const unsigned char *frames[12] = {
            KS_TRAY_NORMAL_0, KS_TRAY_NORMAL_1, KS_TRAY_NORMAL_2, KS_TRAY_NORMAL_3,
            KS_TRAY_NORMAL_4, KS_TRAY_NORMAL_5, KS_TRAY_NORMAL_6, KS_TRAY_NORMAL_7,
            KS_TRAY_NORMAL_8, KS_TRAY_NORMAL_9, KS_TRAY_NORMAL_10, KS_TRAY_NORMAL_11,
        };
        return frames[((frame % 12) + 12) % 12];
    }
    if (set == 1) {
        static const unsigned char *frames[10] = {
            KS_TRAY_WARM_0, KS_TRAY_WARM_1, KS_TRAY_WARM_2, KS_TRAY_WARM_3,
            KS_TRAY_WARM_4, KS_TRAY_WARM_5, KS_TRAY_WARM_6, KS_TRAY_WARM_7,
            KS_TRAY_WARM_8, KS_TRAY_WARM_9,
        };
        return frames[((frame % 10) + 10) % 10];
    }
    if (set == 2) {
        static const unsigned char *frames[8] = {
            KS_TRAY_HOT_0, KS_TRAY_HOT_1, KS_TRAY_HOT_2, KS_TRAY_HOT_3,
            KS_TRAY_HOT_4, KS_TRAY_HOT_5, KS_TRAY_HOT_6, KS_TRAY_HOT_7,
        };
        return frames[((frame % 8) + 8) % 8];
    }
    static const unsigned char *frames[8] = {
        KS_TRAY_CRITICAL_0, KS_TRAY_CRITICAL_1, KS_TRAY_CRITICAL_2, KS_TRAY_CRITICAL_3,
        KS_TRAY_CRITICAL_4, KS_TRAY_CRITICAL_5, KS_TRAY_CRITICAL_6, KS_TRAY_CRITICAL_7,
    };
    return frames[((frame % 8) + 8) % 8];
}

void ks_menubar_set_icon(int32_t set, int32_t frame) {
    if (![NSThread isMainThread] || g_bar == nil || g_bar.item == nil || g_bar.item.button == nil) {
        return;
    }
    const unsigned char *bytes = ks_tray_bytes(set, frame);
    CGColorSpaceRef space = CGColorSpaceCreateDeviceRGB();
    CGDataProviderRef provider = CGDataProviderCreateWithData(NULL, bytes, 36u * 36u * 4u, NULL);
    CGImageRef cg = CGImageCreate(36u, 36u, 8u, 32u, 36u * 4u, space,
                                  kCGImageAlphaLast | kCGBitmapByteOrderDefault,
                                  provider, NULL, false, kCGRenderingIntentDefault);
    if (cg != NULL) {
        NSImage *img = [[NSImage alloc] initWithCGImage:cg size:NSMakeSize(18.0, 18.0)];
        g_bar.item.button.image = img;
    }
    if (cg != NULL) { CGImageRelease(cg); }
    if (provider != NULL) { CGDataProviderRelease(provider); }
    if (space != NULL) { CGColorSpaceRelease(space); }
}

int32_t ks_menubar_alerts_enabled(void) {
    if (g_bar == nil) {
        return 1;
    }
    return g_bar.alertsEnabled ? 1 : 0;
}

int32_t ks_menubar_toggle_alerts(void) {
    if (![NSThread isMainThread] || g_bar == nil) {
        return 1;
    }
    [g_bar toggleAlerts];
    return g_bar.alertsEnabled ? 1 : 0;
}

int32_t ks_menubar_poll(void) {
    if (g_bar == nil) {
        return 0;
    }
    int32_t p = g_bar.pending;
    g_bar.pending = 0;
    return p;
}

void ks_app_activate(void) {
    [NSApp activateIgnoringOtherApps:YES];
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

/* ---- Keychain (KITSARA2 secrets) --------------------------------------- */

static NSString *ks_keychain_service(void) {
    return @"br.com.claudio.kitsara.license";
}

int32_t ks_keychain_get(const uint8_t *key, uint64_t key_len, uint8_t *out, uint64_t cap) {
    if (key == NULL || key_len == 0) {
        return -1;
    }
    @autoreleasepool {
        NSString *account = [[NSString alloc] initWithBytes:key length:(NSUInteger)key_len encoding:NSUTF8StringEncoding];
        if (account == nil) {
            return -1;
        }
        NSDictionary *query = @{
            (__bridge id)kSecClass : (__bridge id)kSecClassGenericPassword,
            (__bridge id)kSecAttrService : ks_keychain_service(),
            (__bridge id)kSecAttrAccount : account,
            (__bridge id)kSecReturnData : @YES,
            (__bridge id)kSecMatchLimit : (__bridge id)kSecMatchLimitOne,
        };
        CFTypeRef result = NULL;
        OSStatus status = SecItemCopyMatching((__bridge CFDictionaryRef)query, &result);
        if (status == errSecItemNotFound) {
            return -2;
        }
        if (status == errSecNotAvailable) {
            return -3;
        }
        if (status != errSecSuccess || result == NULL) {
            return -1;
        }
        NSData *data = CFBridgingRelease(result);
        if (out == NULL || cap < (uint64_t)data.length) {
            return -1;
        }
        memcpy(out, data.bytes, (size_t)data.length);
        return (int32_t)data.length;
    }
}

int32_t ks_keychain_set(const uint8_t *key, uint64_t key_len, const uint8_t *value, uint64_t value_len) {
    if (key == NULL || key_len == 0 || value == NULL) {
        return -1;
    }
    @autoreleasepool {
        NSString *account = [[NSString alloc] initWithBytes:key length:(NSUInteger)key_len encoding:NSUTF8StringEncoding];
        if (account == nil) {
            return -1;
        }
        NSData *data = [NSData dataWithBytes:value length:(NSUInteger)value_len];
        NSDictionary *query = @{
            (__bridge id)kSecClass : (__bridge id)kSecClassGenericPassword,
            (__bridge id)kSecAttrService : ks_keychain_service(),
            (__bridge id)kSecAttrAccount : account,
        };
        NSDictionary *attrs = @{ (__bridge id)kSecValueData : data };
        OSStatus status = SecItemUpdate((__bridge CFDictionaryRef)query, (__bridge CFDictionaryRef)attrs);
        if (status == errSecItemNotFound) {
            NSMutableDictionary *add = [query mutableCopy];
            add[(__bridge id)kSecValueData] = data;
            add[(__bridge id)kSecAttrAccessible] = (__bridge id)kSecAttrAccessibleAfterFirstUnlock;
            status = SecItemAdd((__bridge CFDictionaryRef)add, NULL);
        }
        if (status == errSecNotAvailable) {
            return -3;
        }
        return status == errSecSuccess ? 0 : -1;
    }
}

int32_t ks_keychain_delete(const uint8_t *key, uint64_t key_len) {
    if (key == NULL || key_len == 0) {
        return -1;
    }
    @autoreleasepool {
        NSString *account = [[NSString alloc] initWithBytes:key length:(NSUInteger)key_len encoding:NSUTF8StringEncoding];
        if (account == nil) {
            return -1;
        }
        NSDictionary *query = @{
            (__bridge id)kSecClass : (__bridge id)kSecClassGenericPassword,
            (__bridge id)kSecAttrService : ks_keychain_service(),
            (__bridge id)kSecAttrAccount : account,
        };
        OSStatus status = SecItemDelete((__bridge CFDictionaryRef)query);
        if (status == errSecItemNotFound) {
            return 0;
        }
        if (status == errSecNotAvailable) {
            return -3;
        }
        return status == errSecSuccess ? 0 : -1;
    }
}

/* ---- System telemetry ------------------------------------------------- */

extern uint32_t notify_register_check(const char *name, int *out_token);
extern uint32_t notify_get_state(int token, uint64_t *state);

static int32_t g_ks_pressure_token = -1;
static int32_t g_ks_pressure_tried = 0;

int32_t ks_thermal_pressure(void) {
    if (!g_ks_pressure_tried) {
        g_ks_pressure_tried = 1;
        const char *name = "com.apple.system.thermalpressurelevel";
        void *sym = dlsym((void *)-2, "kOSThermalNotificationPressureLevelName");
        if (sym != NULL) {
            const char *found = *(const char *const *)sym;
            if (found != NULL) {
                name = found;
            }
        }
        int token = 0;
        if (notify_register_check(name, &token) == 0) {
            g_ks_pressure_token = token;
        }
    }
    if (g_ks_pressure_token < 0) {
        return -1;
    }
    uint64_t state = 0;
    if (notify_get_state(g_ks_pressure_token, &state) != 0 || state > 4) {
        return -1;
    }
    return (int32_t)state;
}

#define KS_MAX_CPU 64
static uint64_t g_ks_cpu_prev_busy[KS_MAX_CPU];
static uint64_t g_ks_cpu_prev_total[KS_MAX_CPU];
static uint32_t g_ks_cpu_usage_x1000[KS_MAX_CPU];
static uint32_t g_ks_cpu_total_x1000 = 0;
static int32_t g_ks_cpu_count = 0;

int32_t ks_cpu_refresh(void) {
    natural_t count = 0;
    processor_info_array_t info = NULL;
    mach_msg_type_number_t info_count = 0;
    if (host_processor_info(mach_host_self(), PROCESSOR_CPU_LOAD_INFO, &count, &info, &info_count) != KERN_SUCCESS) {
        return g_ks_cpu_count;
    }
    int32_t n = (int32_t)count;
    if (n > KS_MAX_CPU) {
        n = KS_MAX_CPU;
    }
    uint64_t total_busy = 0;
    uint64_t total_all = 0;
    for (int32_t i = 0; i < n; i++) {
        processor_cpu_load_info_t load = (processor_cpu_load_info_t)info + i;
        uint64_t busy = (uint64_t)load->cpu_ticks[CPU_STATE_USER] + (uint64_t)load->cpu_ticks[CPU_STATE_SYSTEM] +
                        (uint64_t)load->cpu_ticks[CPU_STATE_NICE];
        uint64_t total = busy + (uint64_t)load->cpu_ticks[CPU_STATE_IDLE];
        uint64_t db = busy >= g_ks_cpu_prev_busy[i] ? busy - g_ks_cpu_prev_busy[i] : 0;
        uint64_t dt = total >= g_ks_cpu_prev_total[i] ? total - g_ks_cpu_prev_total[i] : 0;
        uint32_t pct = 0;
        if (dt > 0) {
            double value = (double)db * 100000.0 / (double)dt;
            pct = value > 100000.0 ? 100000u : (uint32_t)(value + 0.5);
        }
        g_ks_cpu_usage_x1000[i] = pct;
        g_ks_cpu_prev_busy[i] = busy;
        g_ks_cpu_prev_total[i] = total;
        total_busy += db;
        total_all += dt;
    }
    g_ks_cpu_count = n;
    g_ks_cpu_total_x1000 = total_all > 0 ? (uint32_t)((double)total_busy * 100000.0 / (double)total_all + 0.5) : 0;
    vm_deallocate(mach_task_self(), (vm_address_t)info, info_count * sizeof(integer_t));
    return g_ks_cpu_count;
}

uint32_t ks_cpu_usage_x1000(int32_t index) {
    if (index < 0 || index >= g_ks_cpu_count) {
        return 0;
    }
    return g_ks_cpu_usage_x1000[index];
}

uint32_t ks_cpu_total_x1000(void) { return g_ks_cpu_total_x1000; }

uint32_t ks_cpu_freq_mhz(int32_t index) {
    (void)index;
    return 0;
}

#define KS_MAX_PROCS 2048
typedef struct {
    pid_t pid;
    char name[64];
    uint64_t mem;
    uint64_t cpu_ns;
    uint32_t cpu_x100;
} KsProcRow;
static KsProcRow g_ks_procs[KS_MAX_PROCS];
static KsProcRow g_ks_prev_procs[KS_MAX_PROCS];
static int32_t g_ks_proc_count = 0;
static int32_t g_ks_prev_proc_count = 0;
static uint64_t g_ks_proc_last_ns = 0;
static mach_timebase_info_data_t g_ks_timebase;
static int32_t g_ks_timebase_ready = 0;

static uint64_t ks_now_ns(void) {
    if (!g_ks_timebase_ready) {
        mach_timebase_info(&g_ks_timebase);
        if (g_ks_timebase.denom == 0) {
            g_ks_timebase.denom = 1;
        }
        g_ks_timebase_ready = 1;
    }
    uint64_t ticks = mach_absolute_time();
    return ticks * (uint64_t)g_ks_timebase.numer / (uint64_t)g_ks_timebase.denom;
}

int32_t ks_proc_refresh(void) {
    uint64_t now = ks_now_ns();
    uint64_t elapsed = g_ks_proc_last_ns != 0 && now > g_ks_proc_last_ns ? now - g_ks_proc_last_ns : 0;
    long ncpu = sysconf(_SC_NPROCESSORS_ONLN);
    if (ncpu < 1) {
        ncpu = 1;
    }
    pid_t pids[KS_MAX_PROCS];
    int listed = proc_listallpids(pids, (int)sizeof(pids));
    if (listed < 0) {
        listed = 0;
    }
    if (listed > KS_MAX_PROCS) {
        listed = KS_MAX_PROCS;
    }
    pid_t self = getpid();
    int32_t out = 0;
    for (int i = 0; i < listed && out < KS_MAX_PROCS; i++) {
        pid_t pid = pids[i];
        if (pid <= 0 || pid == self) {
            continue;
        }
        struct rusage_info_v4 ri;
        if (proc_pid_rusage(pid, RUSAGE_INFO_V4, (rusage_info_t *)&ri) != 0) {
            continue;
        }
        KsProcRow *row = &g_ks_procs[out];
        row->pid = pid;
        char name[64] = {0};
        int n = proc_name(pid, name, sizeof(name));
        if (n <= 0) {
            char path[PROC_PIDPATHINFO_MAXSIZE];
            if (proc_pidpath(pid, path, sizeof(path)) > 0) {
                const char *base = strrchr(path, '/');
                snprintf(name, sizeof(name), "%s", base != NULL ? base + 1 : path);
            }
        }
        snprintf(row->name, sizeof(row->name), "%s", name[0] != 0 ? name : "?");
        row->mem = ri.ri_phys_footprint;
        uint64_t ticks = ri.ri_user_time + ri.ri_system_time;
        row->cpu_ns = ticks * (uint64_t)g_ks_timebase.numer / (uint64_t)g_ks_timebase.denom;
        row->cpu_x100 = 0;
        uint64_t prev = 0;
        int found = 0;
        for (int32_t j = 0; j < g_ks_prev_proc_count; j++) {
            if (g_ks_prev_procs[j].pid == pid) {
                prev = g_ks_prev_procs[j].cpu_ns;
                found = 1;
                break;
            }
        }
        if (elapsed > 0 && found && row->cpu_ns >= prev) {
            double pct = (double)(row->cpu_ns - prev) / (double)elapsed * 100.0 / (double)ncpu;
            if (pct < 0.0) {
                pct = 0.0;
            }
            if (pct > 100.0) {
                pct = 100.0;
            }
            row->cpu_x100 = (uint32_t)(pct * 100.0 + 0.5);
        }
        out++;
    }
    for (int32_t i = 0; i < out; i++) {
        g_ks_prev_procs[i] = g_ks_procs[i];
    }
    g_ks_prev_proc_count = out;
    g_ks_proc_count = out;
    g_ks_proc_last_ns = now;
    return out;
}

uint32_t ks_proc_pid(int32_t index) {
    if (index < 0 || index >= g_ks_proc_count) {
        return 0;
    }
    return (uint32_t)g_ks_procs[index].pid;
}

int32_t ks_proc_name(int32_t index, uint8_t *out, uint64_t cap) {
    if (index < 0 || index >= g_ks_proc_count || out == NULL || cap == 0) {
        return -1;
    }
    size_t len = strnlen(g_ks_procs[index].name, sizeof(g_ks_procs[index].name));
    if ((uint64_t)len > cap) {
        len = (size_t)cap;
    }
    memcpy(out, g_ks_procs[index].name, len);
    return (int32_t)len;
}

uint64_t ks_proc_mem(int32_t index) {
    if (index < 0 || index >= g_ks_proc_count) {
        return 0;
    }
    return g_ks_procs[index].mem;
}

uint32_t ks_proc_cpu_x100(int32_t index) {
    if (index < 0 || index >= g_ks_proc_count) {
        return 0;
    }
    return g_ks_procs[index].cpu_x100;
}

uint64_t ks_mem_used(void) {
    vm_statistics64_data_t vm;
    mach_msg_type_number_t count = HOST_VM_INFO64_COUNT;
    if (host_statistics64(mach_host_self(), HOST_VM_INFO64, (host_info64_t)&vm, &count) != KERN_SUCCESS) {
        return 0;
    }
    vm_size_t page = 0;
    if (host_page_size(mach_host_self(), &page) != KERN_SUCCESS) {
        return 0;
    }
    uint64_t active = vm.active_count > vm.purgeable_count ? (uint64_t)(vm.active_count - vm.purgeable_count) : 0;
    uint64_t pages = active + (uint64_t)vm.wire_count + (uint64_t)vm.compressor_page_count;
    return pages * (uint64_t)page;
}

uint64_t ks_mem_swap_used(void) {
    struct xsw_usage swap;
    size_t len = sizeof(swap);
    if (sysctlbyname("vm.swapusage", &swap, &len, NULL, 0) != 0) {
        return 0;
    }
    return swap.xsu_used;
}

int32_t ks_battery(int32_t kind) {
    int32_t percent = -1;
    int32_t charging = 0;
    int32_t plugged = 0;
    int32_t present = 0;
    CFTypeRef blob = IOPSCopyPowerSourcesInfo();
    if (blob != NULL) {
        CFArrayRef list = IOPSCopyPowerSourcesList(blob);
        if (list != NULL) {
            CFIndex n = CFArrayGetCount(list);
            for (CFIndex i = 0; i < n; i++) {
                CFTypeRef item = CFArrayGetValueAtIndex(list, i);
                CFDictionaryRef desc = IOPSGetPowerSourceDescription(blob, item);
                if (desc == NULL) {
                    continue;
                }
                CFStringRef type = (CFStringRef)CFDictionaryGetValue(desc, CFSTR(kIOPSTypeKey));
                if (type != NULL && CFStringCompare(type, CFSTR(kIOPSInternalBatteryType), 0) != kCFCompareEqualTo) {
                    continue;
                }
                present = 1;
                CFNumberRef cur = (CFNumberRef)CFDictionaryGetValue(desc, CFSTR(kIOPSCurrentCapacityKey));
                CFNumberRef max = (CFNumberRef)CFDictionaryGetValue(desc, CFSTR(kIOPSMaxCapacityKey));
                int ci = 0;
                int mi = 0;
                if (cur != NULL && max != NULL && CFNumberGetValue(cur, kCFNumberIntType, &ci) &&
                    CFNumberGetValue(max, kCFNumberIntType, &mi) && mi > 0) {
                    percent = (int32_t)(((int64_t)ci * 100 + mi / 2) / mi);
                }
                CFBooleanRef is_charging = (CFBooleanRef)CFDictionaryGetValue(desc, CFSTR(kIOPSIsChargingKey));
                if (is_charging != NULL && CFBooleanGetValue(is_charging)) {
                    charging = 1;
                }
                CFStringRef state = (CFStringRef)CFDictionaryGetValue(desc, CFSTR(kIOPSPowerSourceStateKey));
                if (state != NULL && CFStringCompare(state, CFSTR(kIOPSACPowerValue), 0) == kCFCompareEqualTo) {
                    plugged = 1;
                }
            }
            CFRelease(list);
        }
        CFRelease(blob);
    }
    switch (kind) {
        case 0: return percent;
        case 1: return charging;
        case 2: return plugged;
        case 3: return present;
        default: return -1;
    }
}

int32_t ks_mem_pressure_pct(void) {
    int value = 0;
    size_t len = sizeof(value);
    if (sysctlbyname("kern.memorystatus_level", &value, &len, NULL, 0) != 0) {
        return -1;
    }
    if (value < 0 || value > 100) {
        return -1;
    }
    return 100 - value;
}

uint64_t ks_gpu_cores(void) {
    uint64_t cores = 0;
    io_iterator_t iter = 0;
    if (IOServiceGetMatchingServices(kIOMainPortDefault, IOServiceMatching("AGXAccelerator"), &iter) != KERN_SUCCESS) {
        return 0;
    }
    io_service_t service = 0;
    while ((service = IOIteratorNext(iter)) != 0) {
        CFTypeRef value = IORegistryEntryCreateCFProperty(service, CFSTR("gpu-core-count"), kCFAllocatorDefault, 0);
        if (value != NULL) {
            if (CFGetTypeID(value) == CFNumberGetTypeID()) {
                int64_t n = 0;
                if (CFNumberGetValue((CFNumberRef)value, kCFNumberSInt64Type, &n) && n > 0) {
                    cores = (uint64_t)n;
                }
            }
            CFRelease(value);
        }
        IOObjectRelease(service);
        if (cores != 0) {
            break;
        }
    }
    IOObjectRelease(iter);
    return cores;
}

int32_t ks_gpu_usage_x1000(void) {
    int32_t usage = -1;
    io_iterator_t iter = 0;
    if (IOServiceGetMatchingServices(kIOMainPortDefault, IOServiceMatching("AGXAccelerator"), &iter) != KERN_SUCCESS) {
        return -1;
    }
    io_service_t service = 0;
    while ((service = IOIteratorNext(iter)) != 0) {
        CFTypeRef value = IORegistryEntryCreateCFProperty(service, CFSTR("PerformanceStatistics"), kCFAllocatorDefault, 0);
        if (value != NULL) {
            if (CFGetTypeID(value) == CFDictionaryGetTypeID()) {
                CFTypeRef util = CFDictionaryGetValue((CFDictionaryRef)value, CFSTR("Device Utilization %"));
                if (util != NULL && CFGetTypeID(util) == CFNumberGetTypeID()) {
                    int64_t pct = 0;
                    if (CFNumberGetValue((CFNumberRef)util, kCFNumberSInt64Type, &pct)) {
                        if (pct < 0) pct = 0;
                        if (pct > 100) pct = 100;
                        usage = (int32_t)(pct * 1000);
                    }
                }
            }
            CFRelease(value);
        }
        IOObjectRelease(service);
        if (usage >= 0) {
            break;
        }
    }
    IOObjectRelease(iter);
    return usage;
}

int32_t ks_perflevel_count(void) {
    int32_t n = 0;
    size_t len = sizeof(n);
    if (sysctlbyname("hw.nperflevels", &n, &len, NULL, 0) != 0 || n < 0 || n > 8) {
        return 0;
    }
    return n;
}

int32_t ks_perflevel_name(int32_t index, uint8_t *out, uint64_t cap) {
    if (out == NULL || cap == 0) {
        return -1;
    }
    char key[64];
    snprintf(key, sizeof(key), "hw.perflevel%d.name", index);
    char value[64] = {0};
    size_t len = sizeof(value) - 1;
    if (sysctlbyname(key, value, &len, NULL, 0) != 0) {
        return -1;
    }
    if ((uint64_t)len > cap) {
        len = (size_t)cap;
    }
    memcpy(out, value, len);
    return (int32_t)len;
}

uint64_t ks_perflevel_cpus(int32_t index) {
    char key[64];
    snprintf(key, sizeof(key), "hw.perflevel%d.physicalcpu", index);
    uint32_t n = 0;
    size_t len = sizeof(n);
    if (sysctlbyname(key, &n, &len, NULL, 0) != 0) {
        return 0;
    }
    return n;
}

uint64_t ks_disk_total(void) {
    struct statfs st;
    if (statfs("/", &st) != 0) {
        return 0;
    }
    return (uint64_t)st.f_blocks * (uint64_t)st.f_bsize;
}

uint64_t ks_disk_free(void) {
    struct statfs st;
    if (statfs("/", &st) != 0) {
        return 0;
    }
    return (uint64_t)st.f_bavail * (uint64_t)st.f_bsize;
}

int32_t ks_trash_path_out(const uint8_t *path, uint64_t len, uint8_t *out, uint64_t cap) {
    if (path == NULL || len == 0) {
        return -1;
    }
    @autoreleasepool {
        NSString *p = [[NSString alloc] initWithBytes:path length:(NSUInteger)len encoding:NSUTF8StringEncoding];
        if (p == nil) {
            return -1;
        }
        NSURL *url = [NSURL fileURLWithPath:p];
        NSURL *result = nil;
        NSError *error = nil;
        BOOL ok = [[NSFileManager defaultManager] trashItemAtURL:url resultingItemURL:&result error:&error];
        if (!ok) {
            return -1;
        }
        if (out != NULL && cap > 0u && result != nil) {
            NSString *moved = [result path];
            const char *bytes = [moved UTF8String];
            if (bytes != NULL) {
                size_t n = strlen(bytes);
                if (n < (size_t)cap) {
                    memcpy(out, bytes, n);
                    return (int32_t)n;
                }
            }
        }
        return 0;
    }
}

int32_t ks_trash_path(const uint8_t *path, uint64_t len) {
    return ks_trash_path_out(path, len, NULL, 0u);
}

int32_t ks_notify(const uint8_t *title, uint64_t title_len, const uint8_t *body, uint64_t body_len) {
    if (title == NULL || title_len == 0) {
        return -1;
    }
    @autoreleasepool {
        NSString *t = [[NSString alloc] initWithBytes:title length:(NSUInteger)title_len encoding:NSUTF8StringEncoding];
        if (t == nil) {
            return -1;
        }
        NSString *b = @"";
        if (body != NULL && body_len > 0) {
            NSString *parsed = [[NSString alloc] initWithBytes:body length:(NSUInteger)body_len encoding:NSUTF8StringEncoding];
            if (parsed != nil) {
                b = parsed;
            }
        }
        NSUserNotification *note = [[NSUserNotification alloc] init];
        note.title = t;
        note.informativeText = b;
        note.hasActionButton = NO;
        [[NSUserNotificationCenter defaultUserNotificationCenter] deliverNotification:note];
        return 0;
    }
}

int32_t ks_reveal_path(const uint8_t *path, uint64_t len) {
    if (path == NULL || len == 0) {
        return -1;
    }
    @autoreleasepool {
        NSString *p = [[NSString alloc] initWithBytes:path length:(NSUInteger)len encoding:NSUTF8StringEncoding];
        if (p == nil) {
            return -1;
        }
        NSURL *url = [NSURL fileURLWithPath:p];
        [[NSWorkspace sharedWorkspace] activateFileViewerSelectingURLs:@[ url ]];
        return 0;
    }
}

int32_t ks_open_trash(const uint8_t *path, uint64_t len) {
    if (path == NULL || len == 0) {
        return -1;
    }
    @autoreleasepool {
        NSString *p = [[NSString alloc] initWithBytes:path length:(NSUInteger)len encoding:NSUTF8StringEncoding];
        if (p == nil) {
            return -1;
        }
        return [[NSWorkspace sharedWorkspace] openURL:[NSURL fileURLWithPath:p]] ? 0 : -1;
    }
}

int32_t ks_has_full_disk_access(const uint8_t *home, uint64_t len) {
    if (home == NULL || len == 0 || len >= PATH_MAX) {
        return 1;
    }
    char base[PATH_MAX];
    memcpy(base, home, (size_t)len);
    base[len] = '\0';
    const char *probes[] = {
        "Library/Mail",
        "Library/Messages",
        "Library/Safari",
        "Library/Application Support/com.apple.TCC",
    };
    for (size_t i = 0; i < sizeof(probes) / sizeof(probes[0]); i++) {
        char path[PATH_MAX];
        int n = snprintf(path, sizeof(path), "%s/%s", base, probes[i]);
        if (n <= 0 || (size_t)n >= sizeof(path)) {
            continue;
        }
        DIR *dir = opendir(path);
        if (dir != NULL) {
            closedir(dir);
            return 1;
        }
        if (errno == EACCES || errno == EPERM) {
            return 0;
        }
    }
    return 1;
}

int32_t ks_dir_readable(const uint8_t *path, uint64_t len) {
    if (path == NULL || len == 0 || len >= PATH_MAX) {
        return -1;
    }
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

int32_t ks_temp_owned(const uint8_t *path, uint64_t len) {
    (void)path;
    (void)len;
    return 1;
}

static int ks_mac_try_helper(const char *candidate, uint8_t *out, uint64_t cap) {
    if (candidate == NULL || candidate[0] == '\0') {
        return -1;
    }
    struct stat st;
    if (lstat(candidate, &st) != 0 || !S_ISREG(st.st_mode) || access(candidate, X_OK) != 0) {
        return -1;
    }
    if (st.st_uid != 0 && st.st_uid != geteuid()) {
        return -1;
    }
    if ((st.st_mode & (S_IWGRP | S_IWOTH)) != 0) {
        return -1;
    }
    size_t n = strlen(candidate);
    if (out != NULL && cap > 0) {
        if (n >= (size_t)cap) {
            return -1;
        }
        memcpy(out, candidate, n);
    }
    return (int32_t)n;
}

int32_t ks_ai_helper_path(uint8_t *out, uint64_t cap) {
    const char *override = getenv("KITSARA_AI_HELPER");
    if (override != NULL && override[0] != '\0') {
        return ks_mac_try_helper(override, out, cap);
    }
    char exe[PATH_MAX];
    uint32_t size = sizeof(exe);
    if (_NSGetExecutablePath(exe, &size) == 0) {
        char resolved[PATH_MAX];
        const char *base_path = realpath(exe, resolved) != NULL ? resolved : exe;
        char base[PATH_MAX];
        snprintf(base, sizeof(base), "%s", base_path);
        char *slash = strrchr(base, '/');
        if (slash != NULL) {
            *slash = '\0';
            const char *suffixes[] = {
                "/resources/ai/kitsara-ai",
                "/ai/kitsara-ai",
                "/kitsara-ai",
            };
            for (size_t i = 0; i < sizeof(suffixes) / sizeof(suffixes[0]); i++) {
                char cand[PATH_MAX];
                int cn = snprintf(cand, sizeof(cand), "%s%s", base, suffixes[i]);
                if (cn > 0 && (size_t)cn < sizeof(cand)) {
                    int rc = ks_mac_try_helper(cand, out, cap);
                    if (rc >= 0) {
                        return rc;
                    }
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
            int rc = ks_mac_try_helper(relative[i], out, cap);
            if (rc >= 0) {
                return rc;
            }
        }
    }
    return -1;
}

int32_t ks_open_privacy_settings(void) {
    @autoreleasepool {
        NSURL *url = [NSURL URLWithString:@"x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension?Privacy_AllFiles"];
        if (url == nil) {
            return -1;
        }
        return [[NSWorkspace sharedWorkspace] openURL:url] ? 0 : -1;
    }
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

void ks_dir_reset(uint64_t limit) {
    g_ks_dir_seen = 0;
    g_ks_dir_limit = limit == 0u ? 200000u : limit;
    g_ks_dir_exhausted = 0;
    g_ks_dir_started_ms = ks_dir_now_ms();
}

void ks_dir_set_time_budget(uint64_t ms) { g_ks_dir_time_budget_ms = ms; }

int32_t ks_dir_exhausted(void) { return g_ks_dir_exhausted; }

static int ks_dir_stopped(void) {
    if (g_ks_dir_seen >= g_ks_dir_limit) { g_ks_dir_exhausted = 1; return 1; }
    if (g_ks_dir_time_budget_ms > 0u && ks_dir_now_ms() - g_ks_dir_started_ms >= g_ks_dir_time_budget_ms) {
        g_ks_dir_exhausted = 1;
        return 1;
    }
    return 0;
}

static uint64_t ks_bulk_walk(const char *dir, int depth, uint64_t *call_seen, uint64_t call_limit) {
    if (depth > 64 || ks_dir_stopped()) { return 0; }
    if (*call_seen >= call_limit) { g_ks_dir_exhausted = 1; return 0; }
    int fd = open(dir, O_RDONLY | O_DIRECTORY | O_CLOEXEC);
    if (fd < 0) { return 0; }
    struct attrlist attr;
    memset(&attr, 0, sizeof(attr));
    attr.bitmapcount = ATTR_BIT_MAP_COUNT;
    attr.commonattr = ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_NAME | ATTR_CMN_OBJTYPE;
    attr.fileattr = ATTR_FILE_DATALENGTH;
    const size_t bufsize = 16384;
    char *buf = malloc(bufsize);
    if (buf == NULL) { close(fd); return 0; }
    uint64_t total = 0;
    int count;
    int stopped = 0;
    while (!stopped && (count = getattrlistbulk(fd, &attr, buf, bufsize, 0)) > 0) {
        if (ks_dir_stopped()) { break; }
        char *entry = buf;
        for (int i = 0; i < count; i++) {
            uint32_t len = *(uint32_t *)entry;
            if (len == 0) { break; }
            char *p = entry + sizeof(uint32_t);
            attribute_set_t ret = *(attribute_set_t *)p;
            p += sizeof(attribute_set_t);
            char *name = NULL;
            if ((ret.commonattr & ATTR_CMN_NAME) != 0) {
                attrreference_t ref = *(attrreference_t *)p;
                name = p + ref.attr_dataoffset;
                p += sizeof(attrreference_t);
                p = (char *)(((uintptr_t)p + 3u) & ~(uintptr_t)3u);
            }
            fsobj_type_t type = (fsobj_type_t)0;
            if ((ret.commonattr & ATTR_CMN_OBJTYPE) != 0) {
                type = *(fsobj_type_t *)p;
                p += sizeof(fsobj_type_t);
                p = (char *)(((uintptr_t)p + 3u) & ~(uintptr_t)3u);
            }
            off_t size = 0;
            if ((ret.fileattr & ATTR_FILE_DATALENGTH) != 0) {
                size = *(off_t *)p;
                p += sizeof(off_t);
                p = (char *)(((uintptr_t)p + 3u) & ~(uintptr_t)3u);
            }
            if (ks_dir_stopped()) { stopped = 1; break; }
            if (*call_seen >= call_limit) {
                g_ks_dir_exhausted = 1;
                stopped = 1;
                break;
            }
            (*call_seen)++;
            g_ks_dir_seen++;
            if (name != NULL && strcmp(name, ".") != 0 && strcmp(name, "..") != 0) {
                if (type == VDIR) {
                    char child[PATH_MAX];
                    int n = snprintf(child, sizeof(child), "%s/%s", dir, name);
                    if (n > 0 && (size_t)n < sizeof(child)) {
                        total += ks_bulk_walk(child, depth + 1, call_seen, call_limit);
                    }
                } else if (type == VREG) {
                    total += (uint64_t)size;
                }
            }
            entry += len;
        }
    }
    free(buf);
    close(fd);
    return total;
}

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
    uint64_t local = 0;
    return ks_bulk_walk(root, 0, &local, cap);
}


/* ---- IOReport power and frequency sampler ---------------------------- */

#define KS_PWR_MAX_TIERS 4
#define KS_PWR_MAX_FREQS 64
#define KS_PWR_MAX_CORES 128
#define KS_PWR_MAX_STATES 128
#define KS_PWR_MAX_PMP 64
#define KS_PWR_MAX_ACC 32

typedef CFDictionaryRef (*ks_pwr_copy_all_fn)(uint64_t, uint64_t);
typedef void *(*ks_pwr_create_sub_fn)(void *, CFMutableDictionaryRef, CFMutableDictionaryRef *, uint64_t, CFTypeRef);
typedef CFDictionaryRef (*ks_pwr_create_samples_fn)(void *, CFMutableDictionaryRef, CFTypeRef);
typedef CFDictionaryRef (*ks_pwr_delta_fn)(CFDictionaryRef, CFDictionaryRef, CFTypeRef);
typedef CFStringRef (*ks_pwr_get_str_fn)(CFDictionaryRef);
typedef int64_t (*ks_pwr_simple_fn)(CFDictionaryRef, int32_t);
typedef int32_t (*ks_pwr_state_count_fn)(CFDictionaryRef);
typedef CFStringRef (*ks_pwr_state_name_fn)(CFDictionaryRef, int32_t);
typedef int64_t (*ks_pwr_state_res_fn)(CFDictionaryRef, int32_t);
typedef uint64_t (*ks_pwr_channel_id_fn)(CFDictionaryRef);

typedef struct {
    ks_pwr_copy_all_fn copy_all;
    ks_pwr_create_sub_fn create_sub;
    ks_pwr_create_samples_fn create_samples;
    ks_pwr_delta_fn create_delta;
    ks_pwr_get_str_fn get_group;
    ks_pwr_get_str_fn get_subgroup;
    ks_pwr_get_str_fn get_channel;
    ks_pwr_get_str_fn get_unit;
    ks_pwr_simple_fn simple_value;
    ks_pwr_state_count_fn state_count;
    ks_pwr_state_name_fn state_name;
    ks_pwr_state_res_fn state_residency;
    ks_pwr_channel_id_fn get_driver_id;
    ks_pwr_channel_id_fn get_channel_id;
} KsPwrApi;

typedef struct {
    bool has_clpc;
    bool has_em;
    bool has_pmp;
    double clpc;
    double em;
    double pmp;
} KsPwrSource;

typedef struct {
    bool in_pmp;
    bool ok;
    double watts;
} KsPwrPmpCpu;

typedef struct {
    char name[64];
    int64_t val;
} KsPwrResidency;

typedef struct {
    uint8_t type;
    uint8_t index;
} KsPwrCluster;

typedef struct {
    char channel[256];
    uint32_t freq;
    float scaled;
    float active;
} KsPwrTmpCore;

typedef struct {
    char label[4];
    int cores;
    int freqs_len;
    uint32_t freqs[KS_PWR_MAX_FREQS];
    int core_count;
    uint32_t core_freq[KS_PWR_MAX_CORES];
    float core_scaled[KS_PWR_MAX_CORES];
    float core_active[KS_PWR_MAX_CORES];
    uint32_t freq_mhz;
    float scaled;
    float active;
} KsPwrTier;

typedef struct {
    bool initialized;
    bool available;
    bool has_power;
    bool has_cpu_w;
    bool has_gpu_w;
    bool has_ane_w;
    bool has_ram_w;
    bool has_chip_w;
    bool has_sys_w;
    bool has_gpu;
    bool has_cpu_usage;
    bool em_freezes;
    void *ior_lib;
    KsPwrApi api;
    void *subs;
    CFMutableDictionaryRef chan;
    CFDictionaryRef prev;
    uint64_t prev_ns;
    int tier_count;
    KsPwrTier tiers[KS_PWR_MAX_TIERS];
    int gpu_freqs_len;
    uint32_t gpu_freqs[KS_PWR_MAX_FREQS];
    uint32_t gpu_freq_mhz;
    float gpu_scaled;
    float gpu_active;
    float cpu_scaled;
    float cpu_w;
    float gpu_w;
    float ane_w;
    float ram_w;
    float chip_w;
    float sys_w;
} KsPwrState;

static KsPwrState g_ks_pwr;
static KsPwrTmpCore g_ks_tmp_cores[KS_PWR_MAX_TIERS][KS_PWR_MAX_CORES];
static int g_ks_tmp_count[KS_PWR_MAX_TIERS];

static CFStringRef ks_pwr_cfstr(const char *s) {
    return CFStringCreateWithCString(kCFAllocatorDefault, s != NULL ? s : "", kCFStringEncodingUTF8);
}

static void ks_pwr_copy_cfstr(CFStringRef value, char *out, size_t cap) {
    if (out == NULL || cap == 0) { return; }
    out[0] = '\0';
    if (value == NULL || CFGetTypeID(value) != CFStringGetTypeID()) { return; }
    if (!CFStringGetCString(value, out, (CFIndex)cap, kCFStringEncodingUTF8)) { out[0] = '\0'; }
}

static void ks_pwr_set_num(CFMutableDictionaryRef dict, const char *key, int64_t value) {
    CFStringRef k = ks_pwr_cfstr(key);
    CFNumberRef n = CFNumberCreate(kCFAllocatorDefault, kCFNumberSInt64Type, &value);
    CFDictionarySetValue(dict, k, n);
    CFRelease(k);
    CFRelease(n);
}

static void ks_pwr_set_str(CFMutableDictionaryRef dict, const char *key, const char *value) {
    CFStringRef k = ks_pwr_cfstr(key);
    CFStringRef v = ks_pwr_cfstr(value);
    CFDictionarySetValue(dict, k, v);
    CFRelease(k);
    CFRelease(v);
}

static void ks_pwr_set_val(CFMutableDictionaryRef dict, const char *key, CFTypeRef value) {
    CFStringRef k = ks_pwr_cfstr(key);
    CFDictionarySetValue(dict, k, value);
    CFRelease(k);
}

static CFMutableDictionaryRef ks_pwr_clpc_channel(uint64_t driver, uint64_t id,
                                                  const char *name, const char *unit) {
    int64_t channel_type = 1LL | (2LL << 16) | (1LL << 32);
    bool millijoules = strcmp(unit, "mJ") == 0;
    int64_t unit_value = (3LL << 56) | ((millijoules ? 124LL : 118LL) << 32);
    CFMutableDictionaryRef chan = CFDictionaryCreateMutable(kCFAllocatorDefault, 0,
                                                            &kCFTypeDictionaryKeyCallBacks,
                                                            &kCFTypeDictionaryValueCallBacks);
    CFMutableDictionaryRef info = CFDictionaryCreateMutable(kCFAllocatorDefault, 0,
                                                            &kCFTypeDictionaryKeyCallBacks,
                                                            &kCFTypeDictionaryValueCallBacks);
    CFMutableArrayRef legend = CFArrayCreateMutable(kCFAllocatorDefault, 3, &kCFTypeArrayCallBacks);
    int64_t id_value = (int64_t)id;
    CFNumberRef id_num = CFNumberCreate(kCFAllocatorDefault, kCFNumberSInt64Type, &id_value);
    CFNumberRef type_num = CFNumberCreate(kCFAllocatorDefault, kCFNumberSInt64Type, &channel_type);
    CFStringRef name_str = ks_pwr_cfstr(name);
    CFArrayAppendValue(legend, id_num);
    CFArrayAppendValue(legend, type_num);
    CFArrayAppendValue(legend, name_str);
    CFRelease(id_num);
    CFRelease(type_num);
    CFRelease(name_str);
    ks_pwr_set_num(info, "IOReportChannelUnit", unit_value);
    ks_pwr_set_num(chan, "DriverID", (int64_t)driver);
    ks_pwr_set_str(chan, "DriverName", "AppleCLPC");
    ks_pwr_set_str(chan, "IOReportGroupName", "CLPC");
    ks_pwr_set_str(chan, "IOReportSubGroupName", "Energy Counters");
    ks_pwr_set_val(chan, "IOReportChannelInfo", info);
    ks_pwr_set_val(chan, "LegendChannel", legend);
    CFRelease(info);
    CFRelease(legend);
    return chan;
}

static bool ks_pwr_is_pmp_cpu(const char *group, const char *subgroup, const char *channel) {
    if (strcmp(subgroup, "Energy") != 0) { return false; }
    if (strncmp(group, "PMP", 3) != 0) { return false; }
    const char *rest = group + 3;
    while (*rest != '\0') {
        if (*rest < '0' || *rest > '9') { return false; }
        rest++;
    }
    char name[256];
    snprintf(name, sizeof(name), "%s", channel);
    size_t len = strlen(name);
    if (len >= 5 && strcmp(name + len - 5, " SRAM") == 0) {
        name[len - 5] = '\0';
        len -= 5;
    }
    if (len < 4 || name[0] < 'A' || name[0] > 'Z' ||
        name[1] != 'A' || name[2] != 'C' || name[3] != 'C') {
        return false;
    }
    for (size_t i = 4; i < len; i++) {
        if (name[i] < '0' || name[i] > '9') { return false; }
    }
    return true;
}

static bool ks_pwr_filter_basic(const char *group, const char *subgroup,
                                const char *channel, const char *unit) {
    bool valid_energy = strcmp(unit, "mJ") == 0 || strcmp(unit, "uJ") == 0 || strcmp(unit, "nJ") == 0;
    if (strcmp(group, "PMP") == 0 && strcmp(subgroup, "Energy Counters") == 0) {
        if (strncmp(channel, "ANE", 3) == 0 && valid_energy) { return true; }
        if ((strncmp(channel, "DRAM", 4) == 0 || strncmp(channel, "DCS", 3) == 0) && valid_energy) {
            return true;
        }
    }
    if (strcmp(group, "CLPC") == 0 && strcmp(subgroup, "Energy Counters") == 0 &&
        (strcmp(unit, "nJ") == 0 || strcmp(unit, "mJ") == 0)) {
        if (strcmp(channel, "CPU Energy") == 0 || strcmp(channel, "GPU Energy") == 0 ||
            strcmp(channel, "ANE") == 0 || strcmp(channel, "DRAM") == 0 ||
            strcmp(channel, "DCS") == 0 || strcmp(channel, "Package Energy") == 0 ||
            strcmp(channel, "AVE") == 0 || strcmp(channel, "ISP") == 0) {
            return true;
        }
    }
    if (strcmp(group, "Energy Model") == 0) {
        size_t len = strlen(channel);
        if (strcmp(channel, "GPU Energy") == 0) { return true; }
        if (len >= 10 && strcmp(channel + len - 10, "CPU Energy") == 0) { return true; }
        if (strncmp(channel, "ANE", 3) == 0 || strncmp(channel, "DRAM", 4) == 0 ||
            strncmp(channel, "DCS", 3) == 0 || strncmp(channel, "GPU SRAM", 8) == 0) {
            return true;
        }
    }
    if (strcmp(group, "CPU Stats") == 0) {
        return strcmp(subgroup, "CPU Core Performance States") == 0;
    }
    if (strcmp(group, "GPU Stats") == 0) {
        return strcmp(subgroup, "GPU Performance States") == 0;
    }
    return false;
}

typedef struct {
    const char *bundle;
    uint32_t cpu;
    uint32_t gpu;
    uint32_t ane;
    uint32_t ram;
    uint32_t dcs;
    uint32_t chip;
} KsPwrClpcKeys;

static const KsPwrClpcKeys k_ks_clpc_keys[] = {
    { "com.apple.driver.AppleT6000CLPCv3", 0x47479059u, 0x4519bf1eu, 0x9aaa17f8u, 0xd6ca0cfbu, 0x05cac729u, 0x3c7af4b5u },
    { "com.apple.driver.AppleT6002CLPC",   0xb501816bu, 0x9e2c3e8bu, 0x14d5a574u, 0x76704b08u, 0x2d7b7fb2u, 0xe16c1380u },
    { "com.apple.driver.AppleT6020CLPC",   0xe301cd75u, 0x8f34cc7au, 0x7415fb0fu, 0x26244bb6u, 0x5f31a20fu, 0x9877104cu },
    { "com.apple.driver.AppleT6022CLPC",   0x76f5fd21u, 0x90624499u, 0x3c097307u, 0xe8f2ddf9u, 0xfa865a91u, 0xef56ddf3u },
    { "com.apple.driver.AppleT6030CLPC",   0xbe03a01au, 0x472d6c9cu, 0xb8990c38u, 0x23809c0fu, 0xb5944c6au, 0xd9ac8450u },
    { "com.apple.driver.AppleT6031CLPC",   0xd81e0084u, 0x1085f98bu, 0x313a3be1u, 0x65ff699du, 0x10cb1f6au, 0xfc3fce99u },
    { "com.apple.driver.AppleT6032CLPC",   0xf4a21308u, 0x85e80513u, 0x63dc8e25u, 0x63dcaae5u, 0x8cc13c13u, 0xfaa8ecc3u },
    { "com.apple.driver.AppleT6041CLPC",   0x263cf1f0u, 0x22e4cf59u, 0x7849fb5cu, 0xfe932624u, 0x8fc8575cu, 0xf70848a3u },
    { "com.apple.driver.AppleT6050CLPC",   0xd3ab60bbu, 0x27cd4ce5u, 0x8c0f1c59u, 0xf3c81737u, 0x3d89affau, 0x958cfda5u },
    { "com.apple.driver.AppleT6050dCLPC",  0x18b3010eu, 0xedece11au, 0x188bd883u, 0xa33196f9u, 0x0b3c717eu, 0x9ee79a95u },
    { "com.apple.driver.AppleT8103CLPCv3", 0x2cdd31f2u, 0x21becf42u, 0x0667fb81u, 0xc0c20839u, 0x31d3e1e7u, 0xd6858d06u },
    { "com.apple.driver.AppleT8112CLPC",   0xb5435137u, 0x638d9d52u, 0xea089c36u, 0x8b6e0faau, 0x9a6e145au, 0x824bcad4u },
    { "com.apple.driver.AppleT8122CLPC",   0x54b51c99u, 0xce2dd9dcu, 0x960afe2fu, 0x0b9641d3u, 0x0d802b66u, 0x9709cb31u },
    { "com.apple.driver.AppleT8132CLPC",   0x4a854d94u, 0x3b3e3b79u, 0x1ff4a9ecu, 0x9a44d225u, 0xe34048d2u, 0x6ab990d0u },
    { "com.apple.driver.AppleT8140CLPC",   0x9bf54436u, 0xef70589cu, 0x569d941bu, 0x035f5005u, 0x53442391u, 0x7f14616cu },
    { "com.apple.driver.AppleT8142CLPC",   0x43708744u, 0x6a010933u, 0xbc5efdf0u, 0xe13633aau, 0x2b8d7fecu, 0xa65ab9a8u },
    { "com.apple.driver.AppleT8152CLPC",   0x485d4bfcu, 0x11784654u, 0x9380c6bbu, 0xe17c13bfu, 0x4e80dc41u, 0xf6ed063bu },
};

static bool ks_pwr_clpc_duplicate(CFArrayRef selected, uint64_t driver, uint64_t id) {
    if (g_ks_pwr.api.get_driver_id == NULL || g_ks_pwr.api.get_channel_id == NULL) { return false; }
    CFIndex n = CFArrayGetCount(selected);
    for (CFIndex i = 0; i < n; i++) {
        CFTypeRef item = CFArrayGetValueAtIndex(selected, i);
        if (item == NULL || CFGetTypeID(item) != CFDictionaryGetTypeID()) { continue; }
        uint64_t d = g_ks_pwr.api.get_driver_id((CFDictionaryRef)item);
        uint64_t cid = g_ks_pwr.api.get_channel_id((CFDictionaryRef)item);
        if (d == driver && (uint32_t)cid == (uint32_t)id) { return true; }
    }
    return false;
}

static void ks_pwr_append_clpc(CFMutableArrayRef selected, int major) {
    if (major != 27) { return; }
    io_iterator_t iter = 0;
    if (IOServiceGetMatchingServices(kIOMainPortDefault, IOServiceMatching("AppleCLPC"), &iter) != KERN_SUCCESS) {
        return;
    }
    io_service_t service = 0;
    while ((service = IOIteratorNext(iter)) != 0) {
        uint64_t driver = 0;
        if (IORegistryEntryGetRegistryEntryID(service, &driver) != KERN_SUCCESS) {
            IOObjectRelease(service);
            continue;
        }
        CFTypeRef bundle_prop = IORegistryEntryCreateCFProperty(service, CFSTR("CFBundleIdentifier"),
                                                               kCFAllocatorDefault, 0);
        char bundle[256] = {0};
        if (bundle_prop != NULL) {
            if (CFGetTypeID(bundle_prop) == CFStringGetTypeID()) {
                ks_pwr_copy_cfstr((CFStringRef)bundle_prop, bundle, sizeof(bundle));
            }
            CFRelease(bundle_prop);
        }
        IOObjectRelease(service);
        const KsPwrClpcKeys *keys = NULL;
        for (size_t i = 0; i < sizeof(k_ks_clpc_keys) / sizeof(k_ks_clpc_keys[0]); i++) {
            if (strcmp(bundle, k_ks_clpc_keys[i].bundle) == 0) {
                keys = &k_ks_clpc_keys[i];
                break;
            }
        }
        if (keys == NULL) { continue; }
        struct { uint32_t index; uint32_t key; const char *name; const char *unit; } base[] = {
            { 16, keys->cpu, "CPU Energy", "nJ" },
            { 25, keys->gpu, "GPU Energy", "nJ" },
            { 24, keys->ane, "ANE", "nJ" },
            { 26, keys->ram, "DRAM", "nJ" },
            { 27, keys->dcs, "DCS", "nJ" },
            { 9, keys->chip, "Package Energy", "nJ" },
        };
        for (size_t i = 0; i < sizeof(base) / sizeof(base[0]); i++) {
            uint64_t id = ((uint64_t)base[i].index << 32) | (uint64_t)base[i].key;
            if (!ks_pwr_filter_basic("CLPC", "Energy Counters", base[i].name, base[i].unit)) { continue; }
            if (ks_pwr_clpc_duplicate(selected, driver, id)) { continue; }
            CFMutableDictionaryRef ch = ks_pwr_clpc_channel(driver, id, base[i].name, base[i].unit);
            CFArrayAppendValue(selected, ch);
            CFRelease(ch);
        }
        if (strcmp(bundle, "com.apple.driver.AppleT8152CLPC") == 0) {
            struct { uint64_t id; const char *name; const char *unit; } media[] = {
                { (60ULL << 32) | 0x65415645ULL, "AVE", "mJ" },
                { (58ULL << 32) | 0x65495350ULL, "ISP", "mJ" },
            };
            for (size_t i = 0; i < sizeof(media) / sizeof(media[0]); i++) {
                if (ks_pwr_clpc_duplicate(selected, driver, media[i].id)) { continue; }
                CFMutableDictionaryRef ch = ks_pwr_clpc_channel(driver, media[i].id, media[i].name, media[i].unit);
                CFArrayAppendValue(selected, ch);
                CFRelease(ch);
            }
        }
    }
    IOObjectRelease(iter);
}

static bool ks_pwr_sub_has_channel(CFMutableDictionaryRef chan, const char *group, const char *channel) {
    if (chan == NULL) { return false; }
    CFTypeRef arr = CFDictionaryGetValue(chan, CFSTR("IOReportChannels"));
    if (arr == NULL || CFGetTypeID(arr) != CFArrayGetTypeID()) { return false; }
    CFIndex n = CFArrayGetCount((CFArrayRef)arr);
    for (CFIndex i = 0; i < n; i++) {
        CFTypeRef item = CFArrayGetValueAtIndex((CFArrayRef)arr, i);
        if (item == NULL || CFGetTypeID(item) != CFDictionaryGetTypeID()) { continue; }
        char g[128];
        char c[256];
        ks_pwr_copy_cfstr(g_ks_pwr.api.get_group((CFDictionaryRef)item), g, sizeof(g));
        ks_pwr_copy_cfstr(g_ks_pwr.api.get_channel((CFDictionaryRef)item), c, sizeof(c));
        if (strcmp(g, group) == 0 && strcmp(c, channel) == 0) { return true; }
    }
    return false;
}

static bool ks_pwr_try_subscribe(CFDictionaryRef all, bool include_pmp, int major,
                                 void **out_subs, CFMutableDictionaryRef *out_chan) {
    *out_subs = NULL;
    *out_chan = NULL;
    CFTypeRef arr = CFDictionaryGetValue(all, CFSTR("IOReportChannels"));
    if (arr == NULL || CFGetTypeID(arr) != CFArrayGetTypeID()) { return false; }
    CFArrayRef channels = (CFArrayRef)arr;
    CFMutableDictionaryRef chan = CFDictionaryCreateMutableCopy(kCFAllocatorDefault,
                                                                 CFDictionaryGetCount(all), all);
    if (chan == NULL) { return false; }
    CFMutableArrayRef selected = CFArrayCreateMutable(kCFAllocatorDefault, 0, &kCFTypeArrayCallBacks);
    if (selected == NULL) { CFRelease(chan); return false; }
    CFIndex count = CFArrayGetCount(channels);
    for (CFIndex i = 0; i < count; i++) {
        CFTypeRef item = CFArrayGetValueAtIndex(channels, i);
        if (item == NULL || CFGetTypeID(item) != CFDictionaryGetTypeID()) { continue; }
        char group[128];
        char subgroup[128];
        char channel[256];
        char unit[64];
        ks_pwr_copy_cfstr(g_ks_pwr.api.get_group((CFDictionaryRef)item), group, sizeof(group));
        ks_pwr_copy_cfstr(g_ks_pwr.api.get_subgroup((CFDictionaryRef)item), subgroup, sizeof(subgroup));
        ks_pwr_copy_cfstr(g_ks_pwr.api.get_channel((CFDictionaryRef)item), channel, sizeof(channel));
        ks_pwr_copy_cfstr(g_ks_pwr.api.get_unit((CFDictionaryRef)item), unit, sizeof(unit));
        char *u = unit;
        while (*u == ' ' || *u == '\t' || *u == '\n' || *u == '\r') { u++; }
        size_t ul = strlen(u);
        while (ul > 0 && (u[ul - 1] == ' ' || u[ul - 1] == '\t' || u[ul - 1] == '\n' || u[ul - 1] == '\r')) {
            u[--ul] = '\0';
        }
        bool keep = ks_pwr_filter_basic(group, subgroup, channel, u);
        if (!keep && include_pmp && ks_pwr_is_pmp_cpu(group, subgroup, channel)) { keep = true; }
        if (keep) { CFArrayAppendValue(selected, item); }
    }
    ks_pwr_append_clpc(selected, major);
    CFDictionarySetValue(chan, CFSTR("IOReportChannels"), selected);
    void *subs = NULL;
    CFMutableDictionaryRef subscribed = NULL;
    if (CFArrayGetCount(selected) > 0) {
        subs = g_ks_pwr.api.create_sub(NULL, chan, &subscribed, 0, NULL);
    }
    CFRelease(selected);
    CFRelease(chan);
    if (subs == NULL || subscribed == NULL) {
        if (subs != NULL) { CFRelease(subs); }
        if (subscribed != NULL) { CFRelease(subscribed); }
        return false;
    }
    *out_subs = subs;
    *out_chan = subscribed;
    return true;
}

static bool ks_pwr_dvfs(CFDictionaryRef props, const char *key, uint32_t *out, int *out_n,
                        int cap, uint32_t scale) {
    CFStringRef k = ks_pwr_cfstr(key);
    CFTypeRef obj = CFDictionaryGetValue(props, k);
    CFRelease(k);
    if (obj == NULL || CFGetTypeID(obj) != CFDataGetTypeID()) { return false; }
    CFIndex len = CFDataGetLength((CFDataRef)obj);
    int items = (int)(len / 8);
    if (items < 0) { items = 0; }
    if (items > cap) { items = cap; }
    if (scale == 0) { scale = 1; }
    if (items > 0) {
        size_t bytes = (size_t)items * 8u;
        uint8_t *buf = malloc(bytes);
        if (buf == NULL) { return false; }
        CFDataGetBytes((CFDataRef)obj, CFRangeMake(0, (CFIndex)bytes), buf);
        for (int i = 0; i < items; i++) {
            uint8_t *p = buf + (size_t)i * 8u;
            uint32_t freq = (uint32_t)p[0] | ((uint32_t)p[1] << 8) |
                            ((uint32_t)p[2] << 16) | ((uint32_t)p[3] << 24);
            out[i] = freq / scale;
        }
        free(buf);
    }
    *out_n = items;
    return true;
}

static bool ks_pwr_acc_clusters(CFDictionaryRef props, char *ecpu_key, size_t ecap,
                                char *pcpu_key, size_t pcap) {
    CFTypeRef obj = CFDictionaryGetValue(props, CFSTR("acc-clusters"));
    if (obj == NULL || CFGetTypeID(obj) != CFDataGetTypeID()) { return false; }
    CFIndex len = CFDataGetLength((CFDataRef)obj);
    int entries = (int)(len / 8);
    if (entries > KS_PWR_MAX_ACC) { entries = KS_PWR_MAX_ACC; }
    if (entries < 2) { return false; }
    uint8_t buf[KS_PWR_MAX_ACC * 8];
    CFDataGetBytes((CFDataRef)obj, CFRangeMake(0, (CFIndex)entries * 8), buf);
    KsPwrCluster clusters[KS_PWR_MAX_ACC];
    for (int i = 0; i < entries; i++) {
        clusters[i].index = buf[i * 8];
        clusters[i].type = buf[i * 8 + 1];
    }
    for (int i = 1; i < entries; i++) {
        int j = i;
        while (j > 0 && clusters[j - 1].type > clusters[j].type) {
            KsPwrCluster tmp = clusters[j - 1];
            clusters[j - 1] = clusters[j];
            clusters[j] = tmp;
            j--;
        }
    }
    snprintf(ecpu_key, ecap, "voltage-states%u-sram", (unsigned)clusters[entries - 2].index);
    snprintf(pcpu_key, pcap, "voltage-states%u-sram", (unsigned)clusters[entries - 1].index);
    return true;
}

static bool ks_pwr_cpu_freqs(CFDictionaryRef props, const char *default_key, bool is_ecpu,
                             uint32_t scale, uint32_t *out, int *out_n, int cap) {
    if (ks_pwr_dvfs(props, default_key, out, out_n, cap, scale)) { return true; }
    char ecpu_key[64];
    char pcpu_key[64];
    if (!ks_pwr_acc_clusters(props, ecpu_key, sizeof(ecpu_key), pcpu_key, sizeof(pcpu_key))) {
        return false;
    }
    return ks_pwr_dvfs(props, is_ecpu ? ecpu_key : pcpu_key, out, out_n, cap, scale);
}

static uint32_t ks_pwr_sysctl_u32(const char *name, bool *ok) {
    uint32_t value = 0;
    size_t len = sizeof(value);
    if (sysctlbyname(name, &value, &len, NULL, 0) != 0 || len != sizeof(value)) {
        if (ok != NULL) { *ok = false; }
        return 0;
    }
    if (ok != NULL) { *ok = true; }
    return value;
}

static void ks_pwr_sysctl_str(const char *name, char *out, size_t cap) {
    if (out == NULL || cap == 0) { return; }
    out[0] = '\0';
    size_t len = 0;
    if (sysctlbyname(name, NULL, &len, NULL, 0) != 0 || len == 0) { return; }
    if (len > cap) { len = cap; }
    if (sysctlbyname(name, out, &len, NULL, 0) != 0) { out[0] = '\0'; return; }
    out[cap - 1] = '\0';
    size_t actual = strnlen(out, cap);
    if (actual < cap) { out[actual] = '\0'; }
}

static int ks_pwr_os_major(void) {
    char version[64];
    ks_pwr_sysctl_str("kern.osproductversion", version, sizeof(version));
    int major = 0;
    if (version[0] >= '0' && version[0] <= '9') {
        major = (int)strtol(version, NULL, 10);
    }
    return major;
}

static bool ks_pwr_has_legacy_brand(const char *brand) {
    static const char *legacy[] = { "M1", "M2", "M3", "M4", "A1" };
    for (size_t i = 0; i < sizeof(legacy) / sizeof(legacy[0]); i++) {
        if (strstr(brand, legacy[i]) != NULL) { return true; }
    }
    return false;
}

static char ks_pwr_name_label(const char *name) {
    if (strcmp(name, "Efficiency") == 0) { return 'E'; }
    if (strcmp(name, "Performance") == 0) { return 'P'; }
    if (strcmp(name, "Super") == 0) { return 'S'; }
    return '\0';
}

static void ks_pwr_load_tiers(KsPwrState *p, const char *brand) {
    p->tier_count = 0;
    bool ok = false;
    uint32_t n = ks_pwr_sysctl_u32("hw.nperflevels", &ok);
    if (!ok || n < 1 || n > KS_PWR_MAX_TIERS) { return; }
    uint32_t counts[KS_PWR_MAX_TIERS] = {0};
    char names[KS_PWR_MAX_TIERS][64] = {{0}};
    for (uint32_t i = 0; i < n; i++) {
        char key[64];
        snprintf(key, sizeof(key), "hw.perflevel%u.physicalcpu", i);
        bool cok = false;
        counts[i] = ks_pwr_sysctl_u32(key, &cok);
        if (!cok) { return; }
        snprintf(key, sizeof(key), "hw.perflevel%u.name", i);
        ks_pwr_sysctl_str(key, names[i], sizeof(names[i]));
    }
    uint32_t out_counts[KS_PWR_MAX_TIERS] = {0};
    char labels[KS_PWR_MAX_TIERS] = {0};
    bool legacy = ks_pwr_has_legacy_brand(brand);
    if (n == 1) {
        out_counts[0] = counts[0];
        labels[0] = '_';
    } else if (n == 2) {
        out_counts[0] = counts[1];
        out_counts[1] = counts[0];
        labels[0] = legacy ? 'E' : 'P';
        labels[1] = legacy ? 'P' : 'S';
    } else {
        out_counts[0] = counts[2];
        out_counts[1] = counts[1];
        out_counts[2] = counts[0];
        labels[0] = 'E';
        labels[1] = 'P';
        labels[2] = 'S';
    }
    bool names_ok = true;
    char name_labels[KS_PWR_MAX_TIERS] = {0};
    for (uint32_t i = 0; i < n; i++) {
        char mapped = ks_pwr_name_label(names[n - 1 - i]);
        if (mapped == '\0') { names_ok = false; break; }
        name_labels[i] = mapped;
    }
    if (names_ok) {
        for (uint32_t i = 0; i < n; i++) { labels[i] = name_labels[i]; }
    }
    for (uint32_t i = 0; i < n; i++) {
        p->tiers[i].cores = (int)out_counts[i];
        p->tiers[i].label[0] = labels[i];
        p->tiers[i].label[1] = '\0';
    }
    p->tier_count = (int)n;
}

static void ks_pwr_find_pmgr_tables(bool *has_pmgr, uint32_t *ecpu, int *ecpu_n,
                                    uint32_t *pcpu, int *pcpu_n, uint32_t *gpu, int *gpu_n) {
    *has_pmgr = false;
    *ecpu_n = 0;
    *pcpu_n = 0;
    *gpu_n = 0;
    io_iterator_t iter = 0;
    if (IOServiceGetMatchingServices(kIOMainPortDefault, IOServiceMatching("AppleARMIODevice"), &iter) != KERN_SUCCESS) {
        return;
    }
    const char *brand = "";
    char brand_buf[128];
    ks_pwr_sysctl_str("machdep.cpu.brand_string", brand_buf, sizeof(brand_buf));
    brand = brand_buf;
    uint32_t scale = ks_pwr_has_legacy_brand(brand) ? 1000000u : 1000u;
    io_service_t service = 0;
    while ((service = IOIteratorNext(iter)) != 0) {
        io_name_t name;
        name[0] = '\0';
        if (IORegistryEntryGetName(service, name) != KERN_SUCCESS) { name[0] = '\0'; }
        if (strcmp(name, "pmgr") != 0 && strcmp(name, "pmgr-child") != 0) {
            IOObjectRelease(service);
            continue;
        }
        *has_pmgr = true;
        CFMutableDictionaryRef props = NULL;
        if (IORegistryEntryCreateCFProperties(service, &props, kCFAllocatorDefault, 0) == KERN_SUCCESS && props != NULL) {
            if (*ecpu_n == 0) {
                int tmp = 0;
                if (ks_pwr_cpu_freqs(props, "voltage-states1-sram", true, scale, ecpu, &tmp, KS_PWR_MAX_FREQS)) {
                    *ecpu_n = tmp;
                }
            }
            if (*pcpu_n == 0) {
                int tmp = 0;
                if (ks_pwr_cpu_freqs(props, "voltage-states5-sram", false, scale, pcpu, &tmp, KS_PWR_MAX_FREQS)) {
                    *pcpu_n = tmp;
                }
            }
            if (*gpu_n == 0) {
                int tmp = 0;
                if (ks_pwr_dvfs(props, "voltage-states9", gpu, &tmp, KS_PWR_MAX_FREQS, 1000000u)) {
                    *gpu_n = tmp;
                }
            }
            CFRelease(props);
        }
        IOObjectRelease(service);
    }
    IOObjectRelease(iter);
}

static bool ks_pwr_load_api(KsPwrState *p) {
    const char *paths[] = {
        "/System/Library/PrivateFrameworks/IOReport.framework/IOReport",
        "/System/Library/PrivateFrameworks/IOReport.framework/Versions/A/IOReport",
        "/usr/lib/libIOReport.dylib",
    };
    void *handle = NULL;
    for (size_t i = 0; i < sizeof(paths) / sizeof(paths[0]); i++) {
        handle = dlopen(paths[i], RTLD_LAZY | RTLD_LOCAL);
        if (handle != NULL) { break; }
    }
    if (handle == NULL) { return false; }
    KsPwrApi *a = &p->api;
    a->copy_all = (ks_pwr_copy_all_fn)dlsym(handle, "IOReportCopyAllChannels");
    a->create_sub = (ks_pwr_create_sub_fn)dlsym(handle, "IOReportCreateSubscription");
    a->create_samples = (ks_pwr_create_samples_fn)dlsym(handle, "IOReportCreateSamples");
    a->create_delta = (ks_pwr_delta_fn)dlsym(handle, "IOReportCreateSamplesDelta");
    a->get_group = (ks_pwr_get_str_fn)dlsym(handle, "IOReportChannelGetGroup");
    a->get_subgroup = (ks_pwr_get_str_fn)dlsym(handle, "IOReportChannelGetSubGroup");
    a->get_channel = (ks_pwr_get_str_fn)dlsym(handle, "IOReportChannelGetChannelName");
    a->get_unit = (ks_pwr_get_str_fn)dlsym(handle, "IOReportChannelGetUnitLabel");
    a->simple_value = (ks_pwr_simple_fn)dlsym(handle, "IOReportSimpleGetIntegerValue");
    a->state_count = (ks_pwr_state_count_fn)dlsym(handle, "IOReportStateGetCount");
    a->state_name = (ks_pwr_state_name_fn)dlsym(handle, "IOReportStateGetNameForIndex");
    a->state_residency = (ks_pwr_state_res_fn)dlsym(handle, "IOReportStateGetResidency");
    a->get_driver_id = (ks_pwr_channel_id_fn)dlsym(handle, "IOReportChannelGetDriverID");
    a->get_channel_id = (ks_pwr_channel_id_fn)dlsym(handle, "IOReportChannelGetChannelID");
    if (a->copy_all == NULL || a->create_sub == NULL || a->create_samples == NULL ||
        a->create_delta == NULL || a->get_group == NULL || a->get_subgroup == NULL ||
        a->get_channel == NULL || a->get_unit == NULL || a->simple_value == NULL ||
        a->state_count == NULL || a->state_name == NULL || a->state_residency == NULL ||
        a->get_driver_id == NULL || a->get_channel_id == NULL) {
        dlclose(handle);
        memset(a, 0, sizeof(*a));
        return false;
    }
    p->ior_lib = handle;
    return true;
}

static int ks_pwr_read_states(CFDictionaryRef item, KsPwrResidency *states) {
    int count = g_ks_pwr.api.state_count(item);
    if (count <= 0) { return 0; }
    if (count > KS_PWR_MAX_STATES) { count = KS_PWR_MAX_STATES; }
    for (int i = 0; i < count; i++) {
        CFStringRef name = g_ks_pwr.api.state_name(item, i);
        if (name == NULL) {
            snprintf(states[i].name, sizeof(states[i].name), "S%d", i);
        } else {
            ks_pwr_copy_cfstr(name, states[i].name, sizeof(states[i].name));
        }
        states[i].val = g_ks_pwr.api.state_residency(item, i);
    }
    return count;
}

static bool ks_pwr_is_idle_state(const char *name) {
    return strcmp(name, "IDLE") == 0 || strcmp(name, "DOWN") == 0 || strcmp(name, "OFF") == 0;
}

static bool ks_pwr_calc_freq(const KsPwrResidency *states, int n, const uint32_t *freqs, int m,
                             uint32_t *out_freq, float *out_scaled, float *out_active) {
    if (m <= 0 || n <= m) { return false; }
    int offset = 0;
    while (offset < n && ks_pwr_is_idle_state(states[offset].name)) { offset++; }
    if (offset + m > n) { return false; }
    double usage = 0.0;
    double total = 0.0;
    for (int i = 0; i < n; i++) { total += (double)states[i].val; }
    for (int i = 0; i < m; i++) { usage += (double)states[offset + i].val; }
    double avg = 0.0;
    for (int i = 0; i < m; i++) {
        double percent = usage != 0.0 ? (double)states[offset + i].val / usage : 0.0;
        avg += percent * (double)freqs[i];
    }
    double active = total != 0.0 ? usage / total : 0.0;
    double minf = (double)freqs[0];
    double maxf = (double)freqs[m - 1];
    double low = avg > minf ? avg : minf;
    double scaled = maxf != 0.0 ? (low * active) / maxf : 0.0;
    *out_freq = (uint32_t)avg;
    *out_scaled = (float)scaled;
    *out_active = (float)active;
    return true;
}

static bool ks_pwr_parse_kind(const char *channel, int *kind) {
    if (strstr(channel, "PCPU") != NULL) { *kind = 3; return true; }
    if (strstr(channel, "MCPU") != NULL) { *kind = 2; return true; }
    if (strstr(channel, "ECPU") != NULL) { *kind = 1; return true; }
    return false;
}

static int ks_pwr_tier_index(int kind, int tiers) {
    if (tiers <= 0) { return -1; }
    if (kind == 3) { return tiers - 1; }
    if (kind == 2) { return tiers >= 3 ? 1 : 0; }
    return 0;
}

static int ks_pwr_parse_digits(const char *p) {
    int value = 0;
    bool any = false;
    while (*p >= '0' && *p <= '9') {
        value = value * 10 + (*p - '0');
        any = true;
        p++;
    }
    return any ? value : 0;
}

static int ks_pwr_parse_die(const char *channel) {
    if (strncmp(channel, "DIE_", 4) != 0) { return 0; }
    const char *p = channel + 4;
    const char *sep = strchr(p, '_');
    if (sep == NULL || sep == p) { return 0; }
    int value = 0;
    for (const char *q = p; q < sep; q++) {
        if (*q < '0' || *q > '9') { return 0; }
        value = value * 10 + (*q - '0');
    }
    return value;
}

static const char *ks_pwr_core_prefix(const char *channel) {
    static const char *prefixes[] = { "PCPU", "ECPU", "MCPU" };
    for (size_t i = 0; i < sizeof(prefixes) / sizeof(prefixes[0]); i++) {
        if (strstr(channel, prefixes[i]) != NULL) { return prefixes[i]; }
    }
    return NULL;
}

static void ks_pwr_core_sort_key(const char *channel, int *die, int *cluster, int *core) {
    *die = ks_pwr_parse_die(channel);
    *cluster = 0;
    *core = 0;
    const char *prefix = ks_pwr_core_prefix(channel);
    if (prefix == NULL) { return; }
    const char *hit = strstr(channel, prefix);
    const char *suffix = hit + strlen(prefix);
    const char *sep = strstr(suffix, "_CPU");
    if (sep != NULL) {
        if (sep > suffix) {
            char buf[32];
            size_t n = (size_t)(sep - suffix);
            if (n >= sizeof(buf)) { n = sizeof(buf) - 1; }
            memcpy(buf, suffix, n);
            buf[n] = '\0';
            char *end = NULL;
            long v = strtol(buf, &end, 10);
            if (end != buf && *end == '\0' && v >= 0) { *cluster = (int)v; }
        }
        *core = ks_pwr_parse_digits(sep + 4);
    } else {
        *core = ks_pwr_parse_digits(suffix);
    }
}

static void ks_pwr_tmp_add(int tier, const char *channel, uint32_t freq, float scaled, float active) {
    if (tier < 0 || tier >= KS_PWR_MAX_TIERS) { return; }
    for (int i = 0; i < g_ks_tmp_count[tier]; i++) {
        if (strcmp(g_ks_tmp_cores[tier][i].channel, channel) == 0) {
            g_ks_tmp_cores[tier][i].freq = freq;
            g_ks_tmp_cores[tier][i].scaled = scaled;
            g_ks_tmp_cores[tier][i].active = active;
            return;
        }
    }
    if (g_ks_tmp_count[tier] >= KS_PWR_MAX_CORES) { return; }
    KsPwrTmpCore *c = &g_ks_tmp_cores[tier][g_ks_tmp_count[tier]++];
    snprintf(c->channel, sizeof(c->channel), "%s", channel);
    c->freq = freq;
    c->scaled = scaled;
    c->active = active;
}

static bool ks_pwr_tmp_before(const KsPwrTmpCore *a, const KsPwrTmpCore *b) {
    int ad, ac, ao, bd, bc, bo;
    ks_pwr_core_sort_key(a->channel, &ad, &ac, &ao);
    ks_pwr_core_sort_key(b->channel, &bd, &bc, &bo);
    if (ad != bd) { return ad < bd; }
    if (ac != bc) { return ac < bc; }
    if (ao != bo) { return ao < bo; }
    return strcmp(a->channel, b->channel) < 0;
}

static void ks_pwr_src_clpc(KsPwrSource *s, double watts) {
    if (!isfinite(watts) || watts < 0.0) { return; }
    if (!s->has_clpc) { s->has_clpc = true; s->clpc = 0.0; }
    s->clpc += watts;
}

static void ks_pwr_src_pmp(KsPwrSource *s, double watts) {
    if (!isfinite(watts) || watts < 0.0) { return; }
    if (!s->has_pmp) { s->has_pmp = true; s->pmp = 0.0; }
    s->pmp += watts;
}

static void ks_pwr_src_em(KsPwrSource *s, double watts) {
    if (!s->has_em) { s->has_em = true; s->em = 0.0; }
    s->em += watts;
}

static bool ks_pwr_convert_energy(CFDictionaryRef item, const char *unit, double dt, double *out) {
    if (dt <= 0.0) { return false; }
    int64_t raw = g_ks_pwr.api.simple_value(item, 0);
    double val = (double)raw / dt;
    if (strcmp(unit, "mJ") == 0) { val /= 1e3; }
    else if (strcmp(unit, "uJ") == 0) { val /= 1e6; }
    else if (strcmp(unit, "nJ") == 0) { val /= 1e9; }
    else { return false; }
    *out = val;
    return true;
}

static bool ks_pwr_parse_bin(const char *raw, double *out) {
    char buf[128];
    snprintf(buf, sizeof(buf), "%s", raw);
    char *s = buf;
    while (*s != '\0' && isspace((unsigned char)*s)) { s++; }
    size_t len = strlen(s);
    while (len > 0 && isspace((unsigned char)s[len - 1])) { s[--len] = '\0'; }
    if (len == 0 || s[len - 1] != 'W') { return false; }
    s[len - 1] = '\0';
    if (s[0] == '\0') { return false; }
    char *end = NULL;
    double value = strtod(s, &end);
    if (end == s || *end != '\0' || !isfinite(value) || value < 0.0) { return false; }
    *out = value;
    return true;
}

static bool ks_pwr_histogram_watts(const KsPwrResidency *states, int n, double *out) {
    if (n < 2) { return false; }
    double total = 0.0;
    double watts = 0.0;
    for (int i = 0; i < n; i++) {
        double bin = 0.0;
        if (!ks_pwr_parse_bin(states[i].name, &bin)) { return false; }
        if (states[i].val < 0) { return false; }
        total += (double)states[i].val;
        if (i > 0) { watts += bin * (double)states[i].val; }
    }
    *out = total != 0.0 ? watts / total : 0.0;
    return true;
}

static bool ks_pwr_best(const KsPwrSource *s, bool has_smc, double smc, bool em_freezes,
                        bool has_sys, double sys, double *out) {
    if (!em_freezes) {
        if (s->has_clpc) { *out = s->clpc; return true; }
        if (s->has_em) { *out = s->em; return true; }
        if (s->has_pmp) { *out = s->pmp; return true; }
        if (has_smc) { *out = smc; return true; }
        return false;
    }
    if (s->has_clpc) { *out = s->clpc; return true; }
    double candidates[3];
    int n = 0;
    if (s->has_pmp) { candidates[n++] = s->pmp; }
    if (s->has_em) { candidates[n++] = s->em; }
    if (has_smc) { candidates[n++] = smc; }
    bool first_seen = false;
    double first = 0.0;
    for (int i = 0; i < n; i++) {
        double x = candidates[i];
        if (has_sys && sys > 0.0 && x > 10.0 * sys + 100.0) { x = 0.0; }
        if (x > 0.0) { *out = x; return true; }
        if (!first_seen) { first = x; first_seen = true; }
    }
    if (first_seen) { *out = first; return true; }
    return false;
}

static bool ks_pwr_plausible(double watts, bool has_sys, double sys) {
    if (!isfinite(watts) || watts < 0.0) { return false; }
    if (has_sys && sys > 0.0 && watts > sys) { return false; }
    return true;
}

static int32_t ks_pwr_ratio_x1000(float ratio) {
    if (!isfinite(ratio)) { return 0; }
    if (ratio < 0.0f) { ratio = 0.0f; }
    if (ratio > 1.0f) { ratio = 1.0f; }
    return (int32_t)(ratio * 100000.0f + 0.5f);
}

static int32_t ks_pwr_refresh(float smc_sys, float smc_ram) {
    KsPwrState *p = &g_ks_pwr;
    if (!p->initialized || !p->available) { return -1; }
    for (int t = 0; t < KS_PWR_MAX_TIERS; t++) {
        g_ks_tmp_count[t] = 0;
        p->tiers[t].core_count = 0;
        p->tiers[t].freq_mhz = 0;
        p->tiers[t].scaled = 0.0f;
        p->tiers[t].active = 0.0f;
    }
    p->gpu_freq_mhz = 0;
    p->gpu_scaled = 0.0f;
    p->gpu_active = 0.0f;
    p->has_gpu = false;
    p->has_cpu_usage = false;
    p->has_power = false;
    p->has_cpu_w = false;
    p->has_gpu_w = false;
    p->has_ane_w = false;
    p->has_ram_w = false;
    p->has_chip_w = false;
    p->has_sys_w = false;

    KsPwrSource cpu_src = {0};
    KsPwrSource gpu_src = {0};
    KsPwrSource ane_src = {0};
    KsPwrSource ram_src = {0};
    KsPwrSource dcs_src = {0};
    KsPwrSource chip_src = {0};
    KsPwrSource media_src = {0};
    KsPwrPmpCpu pmp_cpu[KS_PWR_MAX_PMP];
    int pmp_cpu_count = 0;

    if (p->subs != NULL && p->chan != NULL) {
        if (p->prev == NULL) {
            p->prev = p->api.create_samples(p->subs, p->chan, NULL);
            p->prev_ns = ks_now_ns();
            if (p->prev == NULL) { return -1; }
        }
        CFDictionaryRef next = p->api.create_samples(p->subs, p->chan, NULL);
        if (next == NULL) { return -1; }
        uint64_t now = ks_now_ns();
        uint64_t elapsed = now > p->prev_ns ? now - p->prev_ns : 1u;
        CFDictionaryRef delta = p->api.create_delta(p->prev, next, NULL);
        CFRelease(p->prev);
        p->prev = next;
        p->prev_ns = now;
        if (delta == NULL) { return -1; }
        double dt = (double)elapsed / 1e9;
        CFTypeRef arr = CFDictionaryGetValue(delta, CFSTR("IOReportChannels"));
        if (arr != NULL && CFGetTypeID(arr) == CFArrayGetTypeID()) {
            CFArrayRef channels = (CFArrayRef)arr;
            CFIndex count = CFArrayGetCount(channels);
            for (CFIndex i = 0; i < count; i++) {
                CFTypeRef obj = CFArrayGetValueAtIndex(channels, i);
                if (obj == NULL || CFGetTypeID(obj) != CFDictionaryGetTypeID()) { continue; }
                CFDictionaryRef item = (CFDictionaryRef)obj;
                char group[128];
                char subgroup[128];
                char channel[256];
                char unit[64];
                ks_pwr_copy_cfstr(p->api.get_group(item), group, sizeof(group));
                ks_pwr_copy_cfstr(p->api.get_subgroup(item), subgroup, sizeof(subgroup));
                ks_pwr_copy_cfstr(p->api.get_channel(item), channel, sizeof(channel));
                ks_pwr_copy_cfstr(p->api.get_unit(item), unit, sizeof(unit));
                char *u = unit;
                while (*u == ' ' || *u == '\t' || *u == '\n' || *u == '\r') { u++; }
                size_t ul = strlen(u);
                while (ul > 0 && (u[ul - 1] == ' ' || u[ul - 1] == '\t' || u[ul - 1] == '\n' || u[ul - 1] == '\r')) {
                    u[--ul] = '\0';
                }

                if (strcmp(group, "CPU Stats") == 0 && strcmp(subgroup, "CPU Core Performance States") == 0) {
                    int kind = 0;
                    if (ks_pwr_parse_kind(channel, &kind)) {
                        int tier = ks_pwr_tier_index(kind, p->tier_count);
                        if (tier >= 0) {
                            KsPwrResidency states[KS_PWR_MAX_STATES];
                            int n = ks_pwr_read_states(item, states);
                            int m = p->tiers[tier].freqs_len;
                            if (m > 0 && n > m) {
                                int active_states = 0;
                                int idx = 0;
                                while (idx < n && ks_pwr_is_idle_state(states[idx].name)) { idx++; }
                                active_states = n - idx;
                                if (active_states >= m) {
                                    uint32_t freq = 0;
                                    float scaled = 0.0f;
                                    float active = 0.0f;
                                    if (ks_pwr_calc_freq(states, n, p->tiers[tier].freqs, m,
                                                         &freq, &scaled, &active)) {
                                        ks_pwr_tmp_add(tier, channel, freq, scaled, active);
                                    }
                                }
                            }
                        }
                    }
                    continue;
                }
                if (strcmp(group, "GPU Stats") == 0 && strcmp(subgroup, "GPU Performance States") == 0) {
                    if (strcmp(channel, "GPUPH") == 0 && p->gpu_freqs_len > 1) {
                        KsPwrResidency states[KS_PWR_MAX_STATES];
                        int n = ks_pwr_read_states(item, states);
                        int m = p->gpu_freqs_len - 1;
                        if (n > m) {
                            uint32_t freq = 0;
                            float scaled = 0.0f;
                            float active = 0.0f;
                            if (ks_pwr_calc_freq(states, n, p->gpu_freqs + 1, m,
                                                 &freq, &scaled, &active)) {
                                p->gpu_freq_mhz = freq;
                                p->gpu_scaled = scaled;
                                p->gpu_active = active;
                                p->has_gpu = true;
                            }
                        }
                    }
                    continue;
                }

                if (strcmp(group, "Energy Model") == 0) {
                    double watts = 0.0;
                    if (ks_pwr_convert_energy(item, u, dt, &watts)) {
                        size_t clen = strlen(channel);
                        if (strcmp(channel, "GPU Energy") == 0) {
                            ks_pwr_src_em(&gpu_src, watts);
                        } else if (clen >= 10 && strcmp(channel + clen - 10, "CPU Energy") == 0) {
                            ks_pwr_src_em(&cpu_src, watts);
                        } else if (strncmp(channel, "ANE", 3) == 0) {
                            ks_pwr_src_em(&ane_src, watts);
                        } else if (strncmp(channel, "DRAM", 4) == 0) {
                            ks_pwr_src_em(&ram_src, watts);
                        } else if (strncmp(channel, "DCS", 3) == 0) {
                            ks_pwr_src_em(&dcs_src, watts);
                        }
                    }
                    continue;
                }

                if (ks_pwr_is_pmp_cpu(group, subgroup, channel)) {
                    KsPwrResidency states[KS_PWR_MAX_STATES];
                    int n = ks_pwr_read_states(item, states);
                    double watts = 0.0;
                    bool ok = ks_pwr_histogram_watts(states, n, &watts);
                    if (pmp_cpu_count < KS_PWR_MAX_PMP) {
                        KsPwrPmpCpu *e = &pmp_cpu[pmp_cpu_count++];
                        e->in_pmp = strcmp(group, "PMP") == 0;
                        e->ok = ok;
                        e->watts = ok ? watts : 0.0;
                    }
                    continue;
                }

                if (strcmp(group, "PMP") == 0 && strcmp(subgroup, "Energy Counters") == 0) {
                    double watts = 0.0;
                    if (strncmp(channel, "ANE", 3) == 0) {
                        if (ks_pwr_convert_energy(item, u, dt, &watts)) { ks_pwr_src_pmp(&ane_src, watts); }
                    } else if (strncmp(channel, "DRAM", 4) == 0 || strncmp(channel, "DCS", 3) == 0) {
                        if (ks_pwr_convert_energy(item, u, dt, &watts)) {
                            if (strncmp(channel, "DCS", 3) == 0) { ks_pwr_src_pmp(&dcs_src, watts); }
                            else { ks_pwr_src_pmp(&ram_src, watts); }
                        }
                    }
                    continue;
                }

                if (strcmp(group, "CLPC") == 0 && strcmp(subgroup, "Energy Counters") == 0) {
                    double watts = 0.0;
                    if (!ks_pwr_convert_energy(item, u, dt, &watts)) { continue; }
                    if (strcmp(channel, "CPU Energy") == 0) { ks_pwr_src_clpc(&cpu_src, watts); }
                    else if (strcmp(channel, "GPU Energy") == 0) { ks_pwr_src_clpc(&gpu_src, watts); }
                    else if (strcmp(channel, "ANE") == 0) { ks_pwr_src_clpc(&ane_src, watts); }
                    else if (strcmp(channel, "DRAM") == 0) { ks_pwr_src_clpc(&ram_src, watts); }
                    else if (strcmp(channel, "DCS") == 0) { ks_pwr_src_clpc(&dcs_src, watts); }
                    else if (strcmp(channel, "Package Energy") == 0) { ks_pwr_src_clpc(&chip_src, watts); }
                    else if (strcmp(channel, "AVE") == 0 || strcmp(channel, "ISP") == 0) {
                        ks_pwr_src_clpc(&media_src, watts);
                    }
                }
            }
        }
        CFRelease(delta);
    }

    if (pmp_cpu_count > 0) {
        bool bare = false;
        for (int i = 0; i < pmp_cpu_count; i++) {
            if (pmp_cpu[i].in_pmp) { bare = true; break; }
        }
        bool any = false;
        bool all_ok = true;
        double total = 0.0;
        for (int i = 0; i < pmp_cpu_count; i++) {
            if (pmp_cpu[i].in_pmp != bare) { continue; }
            any = true;
            if (!pmp_cpu[i].ok) { all_ok = false; }
            else { total += pmp_cpu[i].watts; }
        }
        if (any && all_ok && isfinite(total) && total >= 0.0) {
            cpu_src.has_pmp = true;
            cpu_src.pmp = total;
        }
    }

    double total_scaled = 0.0;
    double total_cores = 0.0;
    for (int t = 0; t < p->tier_count; t++) {
        KsPwrTier *tier = &p->tiers[t];
        KsPwrTmpCore *tmp = g_ks_tmp_cores[t];
        int n = g_ks_tmp_count[t];
        for (int i = 1; i < n; i++) {
            int j = i;
            while (j > 0 && ks_pwr_tmp_before(&tmp[j], &tmp[j - 1])) {
                KsPwrTmpCore swap = tmp[j - 1];
                tmp[j - 1] = tmp[j];
                tmp[j] = swap;
                j--;
            }
        }
        int keep = n > KS_PWR_MAX_CORES ? KS_PWR_MAX_CORES : n;
        tier->core_count = keep;
        if (keep > 0) { p->has_cpu_usage = true; }
        double sum_freq = 0.0;
        double sum_scaled = 0.0;
        double sum_active = 0.0;
        for (int i = 0; i < keep; i++) {
            tier->core_freq[i] = tmp[i].freq;
            tier->core_scaled[i] = tmp[i].scaled;
            tier->core_active[i] = tmp[i].active;
            sum_freq += (double)tmp[i].freq;
            sum_scaled += (double)tmp[i].scaled;
            sum_active += (double)tmp[i].active;
        }
        double avg = keep > 0 ? sum_freq / (double)keep : 0.0;
        double min_freq = tier->freqs_len > 0 ? (double)tier->freqs[0] : 0.0;
        double freq = avg > min_freq ? avg : min_freq;
        tier->freq_mhz = (uint32_t)freq;
        double cores = (double)(keep > tier->cores ? keep : tier->cores);
        tier->scaled = cores != 0.0 ? (float)(sum_scaled / cores) : 0.0f;
        tier->active = cores != 0.0 ? (float)(sum_active / cores) : 0.0f;
        total_scaled += sum_scaled;
        total_cores += cores;
    }
    p->cpu_scaled = total_cores != 0.0 ? (float)(total_scaled / total_cores) : 0.0f;

    bool has_sys = isfinite(smc_sys) && smc_sys >= 0.0f;
    bool has_ram_smc = isfinite(smc_ram) && smc_ram >= 0.0f;
    double sys = has_sys ? (double)smc_sys : 0.0;
    double ram_smc = has_ram_smc ? (double)smc_ram : 0.0;
    double cpu_power = 0.0;
    double gpu_power = 0.0;
    double ane_power = 0.0;
    double ram_power = 0.0;
    double dcs_power = 0.0;
    bool has_cpu_w = ks_pwr_best(&cpu_src, false, 0.0, p->em_freezes, has_sys, sys, &cpu_power);
    if (has_cpu_w && !ks_pwr_plausible(cpu_power, has_sys, sys)) { has_cpu_w = false; }
    if (!has_cpu_w) { cpu_power = 0.0; }
    bool has_gpu_w = ks_pwr_best(&gpu_src, false, 0.0, p->em_freezes, has_sys, sys, &gpu_power);
    if (has_gpu_w && !ks_pwr_plausible(gpu_power, has_sys, sys)) { has_gpu_w = false; }
    if (!has_gpu_w) { gpu_power = 0.0; }
    bool has_ane_w = ks_pwr_best(&ane_src, false, 0.0, p->em_freezes, has_sys, sys, &ane_power);
    if (has_ane_w && !ks_pwr_plausible(ane_power, has_sys, sys)) { has_ane_w = false; }
    if (!has_ane_w) { ane_power = 0.0; }
    bool has_ram = ks_pwr_best(&ram_src, has_ram_smc, ram_smc, p->em_freezes, has_sys, sys, &ram_power);
    if (has_ram && !ks_pwr_plausible(ram_power, has_sys, sys)) { has_ram = false; }
    if (!has_ram) { ram_power = 0.0; }
    bool has_dcs = ks_pwr_best(&dcs_src, false, 0.0, p->em_freezes, has_sys, sys, &dcs_power);
    if (has_dcs && !ks_pwr_plausible(dcs_power, has_sys, sys)) { has_dcs = false; }
    if (!has_dcs) { dcs_power = 0.0; }
    bool has_chip_clpc = chip_src.has_clpc;
    double chip_power = has_chip_clpc ? chip_src.clpc : 0.0;
    if (has_chip_clpc && !ks_pwr_plausible(chip_power, has_sys, sys)) { has_chip_clpc = false; }
    if (!has_chip_clpc) { chip_power = 0.0; }
    bool has_media_w = media_src.has_clpc;
    double media_power = has_media_w ? media_src.clpc : 0.0;
    if (has_media_w && !ks_pwr_plausible(media_power, has_sys, sys)) { has_media_w = false; }
    if (!has_media_w) { media_power = 0.0; }
    double parts = cpu_power + gpu_power + ane_power + ram_power + dcs_power + media_power;
    bool has_chip_w = has_chip_clpc || has_cpu_w || has_gpu_w || has_ane_w || has_ram || has_dcs || has_media_w;
    double total_chip = has_chip_w ? chip_power : 0.0;
    if (parts > total_chip) { total_chip = parts; }
    bool has_sys_w = has_sys || has_chip_w;
    double sys_power = has_sys && sys > total_chip ? sys : total_chip;
    p->cpu_w = (float)cpu_power;
    p->gpu_w = (float)gpu_power;
    p->ane_w = (float)ane_power;
    p->ram_w = (float)ram_power;
    p->chip_w = (float)total_chip;
    p->sys_w = (float)sys_power;
    p->has_cpu_w = has_cpu_w;
    p->has_gpu_w = has_gpu_w;
    p->has_ane_w = has_ane_w;
    p->has_ram_w = has_ram;
    p->has_chip_w = has_chip_w;
    p->has_sys_w = has_sys_w;
    p->has_power = true;
    return 0;
}

int32_t ks_power_init(void) {
    KsPwrState *p = &g_ks_pwr;
    if (p->initialized) { return p->available ? 0 : -1; }
    memset(p, 0, sizeof(*p));
    p->initialized = true;
    p->available = false;
    bool has_pmgr = false;
    uint32_t ecpu[KS_PWR_MAX_FREQS];
    uint32_t pcpu[KS_PWR_MAX_FREQS];
    uint32_t gpu[KS_PWR_MAX_FREQS];
    int ecpu_n = 0;
    int pcpu_n = 0;
    int gpu_n = 0;
    ks_pwr_find_pmgr_tables(&has_pmgr, ecpu, &ecpu_n, pcpu, &pcpu_n, gpu, &gpu_n);
    if (has_pmgr && (ecpu_n == 0 || pcpu_n == 0)) { return -1; }

    char brand[128];
    ks_pwr_sysctl_str("machdep.cpu.brand_string", brand, sizeof(brand));
    ks_pwr_load_tiers(p, brand);
    for (int t = 0; t < p->tier_count; t++) {
        const uint32_t *src = (t == 0) ? ecpu : pcpu;
        int n = (t == 0) ? ecpu_n : pcpu_n;
        if (n > KS_PWR_MAX_FREQS) { n = KS_PWR_MAX_FREQS; }
        p->tiers[t].freqs_len = n;
        for (int i = 0; i < n; i++) { p->tiers[t].freqs[i] = src[i]; }
    }
    p->gpu_freqs_len = gpu_n > KS_PWR_MAX_FREQS ? KS_PWR_MAX_FREQS : gpu_n;
    for (int i = 0; i < p->gpu_freqs_len; i++) { p->gpu_freqs[i] = gpu[i]; }

    if (!ks_pwr_load_api(p)) { return -1; }

    int major = ks_pwr_os_major();
    p->em_freezes = major >= 27;
    CFDictionaryRef all = p->api.copy_all(0, 0);
    if (all == NULL) {
        dlclose(p->ior_lib);
        p->ior_lib = NULL;
        memset(&p->api, 0, sizeof(p->api));
        return -1;
    }
    void *subs = NULL;
    CFMutableDictionaryRef chan = NULL;
    bool first = ks_pwr_try_subscribe(all, false, major, &subs, &chan);
    if (p->em_freezes && !(first && ks_pwr_sub_has_channel(chan, "CLPC", "CPU Energy"))) {
        void *subs2 = NULL;
        CFMutableDictionaryRef chan2 = NULL;
        if (ks_pwr_try_subscribe(all, true, major, &subs2, &chan2)) {
            if (subs != NULL) { CFRelease(subs); }
            if (chan != NULL) { CFRelease(chan); }
            subs = subs2;
            chan = chan2;
            first = true;
        }
    }
    CFRelease(all);
    p->subs = first ? subs : NULL;
    p->chan = first ? chan : NULL;
    if (p->subs == NULL || p->chan == NULL) {
        if (p->chan != NULL) { CFRelease(p->chan); p->chan = NULL; }
        if (p->subs != NULL) { CFRelease(p->subs); p->subs = NULL; }
        if (p->ior_lib != NULL) { dlclose(p->ior_lib); p->ior_lib = NULL; }
        memset(&p->api, 0, sizeof(p->api));
        return -1;
    }
    p->prev = p->api.create_samples(p->subs, p->chan, NULL);
    if (p->prev == NULL) {
        CFRelease(p->chan); p->chan = NULL;
        CFRelease(p->subs); p->subs = NULL;
        dlclose(p->ior_lib); p->ior_lib = NULL;
        memset(&p->api, 0, sizeof(p->api));
        return -1;
    }
    p->prev_ns = ks_now_ns();
    p->available = true;
    return 0;
}

void ks_power_close(void) {
    KsPwrState *p = &g_ks_pwr;
    if (!p->initialized) { return; }
    if (p->prev != NULL) { CFRelease(p->prev); p->prev = NULL; }
    if (p->chan != NULL) { CFRelease(p->chan); p->chan = NULL; }
    if (p->subs != NULL) { CFRelease(p->subs); p->subs = NULL; }
    if (p->ior_lib != NULL) { dlclose(p->ior_lib); p->ior_lib = NULL; }
    memset(p, 0, sizeof(*p));
}

int32_t ks_power_refresh(float smc_sys, float smc_ram) {
    return ks_pwr_refresh(smc_sys, smc_ram);
}

int32_t ks_power_available(void) {
    return g_ks_pwr.initialized && g_ks_pwr.available ? 1 : 0;
}

float ks_power_w(int32_t kind) {
    if (!g_ks_pwr.has_power) { return -1.0f; }
    switch (kind) {
        case 0: return g_ks_pwr.has_cpu_w ? g_ks_pwr.cpu_w : -1.0f;
        case 1: return g_ks_pwr.has_gpu_w ? g_ks_pwr.gpu_w : -1.0f;
        case 2: return g_ks_pwr.has_ane_w ? g_ks_pwr.ane_w : -1.0f;
        case 3: return g_ks_pwr.has_ram_w ? g_ks_pwr.ram_w : -1.0f;
        case 4: return g_ks_pwr.has_chip_w ? g_ks_pwr.chip_w : -1.0f;
        case 5: return g_ks_pwr.has_sys_w ? g_ks_pwr.sys_w : -1.0f;
        default: return -1.0f;
    }
}

int32_t ks_power_cpu_usage_x1000(void) {
    if (!g_ks_pwr.has_power || !g_ks_pwr.has_cpu_usage) { return -1; }
    return ks_pwr_ratio_x1000(g_ks_pwr.cpu_scaled);
}

int32_t ks_power_gpu_usage_x1000(void) {
    if (!g_ks_pwr.has_power || !g_ks_pwr.has_gpu) { return -1; }
    return ks_pwr_ratio_x1000(g_ks_pwr.gpu_scaled);
}

int32_t ks_power_tier_count(void) {
    if (!g_ks_pwr.has_power) { return 0; }
    return g_ks_pwr.tier_count;
}

uint32_t ks_power_tier_char(int32_t tier) {
    if (!g_ks_pwr.has_power || tier < 0 || tier >= g_ks_pwr.tier_count) { return 0; }
    return (uint8_t)g_ks_pwr.tiers[tier].label[0];
}

uint32_t ks_power_tier_freq_mhz(int32_t tier) {
    if (!g_ks_pwr.has_power || tier < 0 || tier >= g_ks_pwr.tier_count) { return 0; }
    return g_ks_pwr.tiers[tier].freq_mhz;
}

int32_t ks_power_tier_core_count(int32_t tier) {
    if (!g_ks_pwr.has_power || tier < 0 || tier >= g_ks_pwr.tier_count) { return 0; }
    return g_ks_pwr.tiers[tier].core_count;
}

int32_t ks_power_tier_core_usage_x1000(int32_t tier, int32_t core) {
    if (!g_ks_pwr.has_power || tier < 0 || tier >= g_ks_pwr.tier_count) { return -1; }
    if (core < 0 || core >= g_ks_pwr.tiers[tier].core_count) { return -1; }
    return ks_pwr_ratio_x1000(g_ks_pwr.tiers[tier].core_scaled[core]);
}

uint32_t ks_power_tier_core_freq_mhz(int32_t tier, int32_t core) {
    if (!g_ks_pwr.has_power || tier < 0 || tier >= g_ks_pwr.tier_count) { return 0; }
    if (core < 0 || core >= g_ks_pwr.tiers[tier].core_count) { return 0; }
    return g_ks_pwr.tiers[tier].core_freq[core];
}

uint32_t ks_power_freq_mhz(int32_t kind) {
    if (!g_ks_pwr.has_power) { return 0; }
    if (kind == 0) {
        uint32_t best = 0;
        for (int t = 0; t < g_ks_pwr.tier_count; t++) {
            if (g_ks_pwr.tiers[t].freq_mhz > best) { best = g_ks_pwr.tiers[t].freq_mhz; }
        }
        return best;
    }
    if (kind == 1) { return g_ks_pwr.gpu_freq_mhz; }
    char want = kind == 2 ? 'P' : (kind == 3 ? 'E' : (kind == 4 ? 'S' : '\0'));
    if (want != '\0') {
        for (int t = 0; t < g_ks_pwr.tier_count; t++) {
            if (g_ks_pwr.tiers[t].label[0] == want) { return g_ks_pwr.tiers[t].freq_mhz; }
        }
    }
    return 0;
}

int32_t ks_is_vm(void) {
    bool ok = false;
    uint32_t value = ks_pwr_sysctl_u32("kern.hv_vmm_present", &ok);
    return ok && value != 0 ? 1 : 0;
}

int32_t ks_is_mac(void) { return 1; }
