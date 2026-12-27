/* Linux tray icon: StatusNotifierItem plus its com.canonical.dbusmenu menu.
 *
 * libdbus is opened with dlopen, so the build needs no D-Bus headers and a machine without D-Bus
 * only loses the icon. Everything here runs on the UI thread and, after ks_menubar_init, nothing
 * waits for a reply: ks_menubar_poll reads what has arrived and answers it.
 */
#define _DEFAULT_SOURCE
#include <dlfcn.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>

#include "kitsara_ffi.h"
#include "tray_icons.h"

/* ---- libdbus subset ----------------------------------------------------- */

typedef struct DBusConnection DBusConnection;
typedef struct DBusMessage DBusMessage;
/* Public ABI struct is 14 words or less; the spare room is never read. */
typedef struct { void *words[16]; } DBusMessageIter;

enum {
    BUS_SESSION = 0,
    NAME_DO_NOT_QUEUE = 4,
    MSG_CALL = 1, MSG_RETURN = 2, MSG_ERROR = 3, MSG_SIGNAL = 4,
    T_ARRAY = 'a', T_BOOL = 'b', T_BYTE = 'y', T_DICT = 'e', T_INT = 'i', T_PATH = 'o',
    T_STRING = 's', T_STRUCT = 'r', T_UINT = 'u', T_VARIANT = 'v',
};

#define DBUS_FUNCTIONS(X) \
    X(DBusConnection *, bus_get_private, (int, void *)) \
    X(int, bus_request_name, (DBusConnection *, const char *, unsigned, void *)) \
    X(void, bus_add_match, (DBusConnection *, const char *, void *)) \
    X(void, connection_set_exit_on_disconnect, (DBusConnection *, uint32_t)) \
    X(uint32_t, connection_get_is_connected, (DBusConnection *)) \
    X(uint32_t, connection_read_write, (DBusConnection *, int)) \
    X(DBusMessage *, connection_pop_message, (DBusConnection *)) \
    X(uint32_t, connection_send, (DBusConnection *, DBusMessage *, uint32_t *)) \
    X(void, connection_flush, (DBusConnection *)) \
    X(void, connection_close, (DBusConnection *)) \
    X(void, connection_unref, (DBusConnection *)) \
    X(DBusMessage *, message_new_method_call, (const char *, const char *, const char *, const char *)) \
    X(DBusMessage *, message_new_method_return, (DBusMessage *)) \
    X(DBusMessage *, message_new_error, (DBusMessage *, const char *, const char *)) \
    X(DBusMessage *, message_new_signal, (const char *, const char *, const char *)) \
    X(void, message_set_auto_start, (DBusMessage *, uint32_t)) \
    X(uint32_t, message_get_no_reply, (DBusMessage *)) \
    X(int, message_get_type, (DBusMessage *)) \
    X(uint32_t, message_get_reply_serial, (DBusMessage *)) \
    X(const char *, message_get_path, (DBusMessage *)) \
    X(const char *, message_get_interface, (DBusMessage *)) \
    X(const char *, message_get_member, (DBusMessage *)) \
    X(void, message_unref, (DBusMessage *)) \
    X(uint32_t, message_iter_init, (DBusMessage *, DBusMessageIter *)) \
    X(uint32_t, message_iter_next, (DBusMessageIter *)) \
    X(int, message_iter_get_arg_type, (DBusMessageIter *)) \
    X(void, message_iter_get_basic, (DBusMessageIter *, void *)) \
    X(void, message_iter_recurse, (DBusMessageIter *, DBusMessageIter *)) \
    X(void, message_iter_init_append, (DBusMessage *, DBusMessageIter *)) \
    X(uint32_t, message_iter_append_basic, (DBusMessageIter *, int, const void *)) \
    X(uint32_t, message_iter_append_fixed_array, (DBusMessageIter *, int, const void *, int)) \
    X(uint32_t, message_iter_open_container, (DBusMessageIter *, int, const char *, DBusMessageIter *)) \
    X(uint32_t, message_iter_close_container, (DBusMessageIter *, DBusMessageIter *))

static struct {
#define X(ret, name, args) ret (*name) args;
    DBUS_FUNCTIONS(X)
#undef X
} bus;

static int bus_load(void) {
    static int state = 0; /* 0 untried, 1 loaded, -1 unavailable */
    if (state != 0) { return state; }
    state = -1;
    void *lib = dlopen("libdbus-1.so.3", RTLD_NOW | RTLD_LOCAL);
    if (lib == NULL) { return state; }
#define X(ret, name, args) \
    *(void **)&bus.name = dlsym(lib, "dbus_" #name); \
    if (bus.name == NULL) { return state; }
    DBUS_FUNCTIONS(X)
#undef X
    state = 1;
    return state;
}

/* ---- State -------------------------------------------------------------- */

#define ITEM_PATH "/StatusNotifierItem"
#define ITEM_IFACE "org.kde.StatusNotifierItem"
#define MENU_PATH "/MenuBar"
#define MENU_IFACE "com.canonical.dbusmenu"
#define PROPS_IFACE "org.freedesktop.DBus.Properties"
#define WATCHER "org.kde.StatusNotifierWatcher"
#define WATCHER_PATH "/StatusNotifierWatcher"
#define LABEL_GUIDE "● 100°C"

/* Menu ids double as the ks_menubar_poll action, except for the header and separators. */
enum { ITEM_QUIT = 2, ITEM_OPEN = 3, ITEM_STORAGE = 4, ITEM_ALERTS = 5, ITEM_HEADER = 10 };
static const int32_t MENU[] = { ITEM_HEADER, 11, ITEM_OPEN, ITEM_STORAGE, 12, ITEM_ALERTS, 13, ITEM_QUIT };
#define MENU_LEN (sizeof(MENU) / sizeof(MENU[0]))

static DBusConnection *g_conn = NULL;
static char g_name[64];
static char g_label[64];
static int32_t g_alerts_enabled = 1;
static int32_t g_pending = 0;
static int32_t g_icon_set = -1;
static int32_t g_icon_frame = 0;
static int g_icon_fetched = 1;   /* a host has read the current pixmap */
static uint64_t g_icon_sent_ms = 0;
static int g_registered = 0;     /* the watcher accepted this item */
static int g_host = 0;           /* a panel is actually showing items */
static uint32_t g_register_serial = 0;
static uint32_t g_host_serial = 0;

static uint64_t now_ms(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000u + (uint64_t)ts.tv_nsec / 1000000u;
}

/* libdbus aborts the process on invalid UTF-8, so text is checked before it gets there. */
static int utf8_ok(const uint8_t *s, size_t len) {
    size_t i = 0;
    while (i < len) {
        uint8_t c = s[i];
        size_t extra = c < 0x80 ? 0 : (c >= 0xC2 && c <= 0xDF) ? 1 : (c & 0xF0) == 0xE0 ? 2 : (c >= 0xF0 && c <= 0xF4) ? 3 : 4;
        if (c == 0 || extra == 4 || i + extra >= len) { return 0; }
        for (size_t k = 1; k <= extra; k++) {
            if ((s[i + k] & 0xC0) != 0x80) { return 0; }
        }
        if ((c == 0xE0 && s[i + 1] < 0xA0) || (c == 0xED && s[i + 1] > 0x9F) ||
            (c == 0xF0 && s[i + 1] < 0x90) || (c == 0xF4 && s[i + 1] > 0x8F)) { return 0; }
        i += extra + 1;
    }
    return 1;
}

/* ---- Writing values ----------------------------------------------------- */

static void put_str(DBusMessageIter *it, const char *s) { bus.message_iter_append_basic(it, T_STRING, &s); }
static void put_int(DBusMessageIter *it, int32_t v) { bus.message_iter_append_basic(it, T_INT, &v); }
static void put_uint(DBusMessageIter *it, uint32_t v) { bus.message_iter_append_basic(it, T_UINT, &v); }
static void put_bool(DBusMessageIter *it, uint32_t v) { bus.message_iter_append_basic(it, T_BOOL, &v); }

static void put_variant(DBusMessageIter *it, int type, const char *sig, const void *value) {
    DBusMessageIter var;
    bus.message_iter_open_container(it, T_VARIANT, sig, &var);
    bus.message_iter_append_basic(&var, type, value);
    bus.message_iter_close_container(it, &var);
}
static void put_variant_str(DBusMessageIter *it, const char *s) { put_variant(it, T_STRING, "s", &s); }

static void open_entry(DBusMessageIter *dict, DBusMessageIter *entry, const char *key) {
    bus.message_iter_open_container(dict, T_DICT, NULL, entry);
    put_str(entry, key);
}

static void put_pixmaps(DBusMessageIter *it, int with_icon) {
    DBusMessageIter arr;
    bus.message_iter_open_container(it, T_ARRAY, "(iiay)", &arr);
    if (with_icon) {
        /* RGBA to ARGB, both byte-ordered, as the specification asks. */
        const unsigned char *rgba = ks_tray_bytes(g_icon_set, g_icon_frame);
        uint8_t argb[36 * 36 * 4];
        for (size_t i = 0; i < sizeof(argb); i += 4) {
            argb[i] = rgba[i + 3];
            argb[i + 1] = rgba[i];
            argb[i + 2] = rgba[i + 1];
            argb[i + 3] = rgba[i + 2];
        }
        const uint8_t *bytes = argb;
        DBusMessageIter st, data;
        bus.message_iter_open_container(&arr, T_STRUCT, NULL, &st);
        put_int(&st, 36);
        put_int(&st, 36);
        bus.message_iter_open_container(&st, T_ARRAY, "y", &data);
        bus.message_iter_append_fixed_array(&data, T_BYTE, &bytes, (int)sizeof(argb));
        bus.message_iter_close_container(&st, &data);
        bus.message_iter_close_container(&arr, &st);
    }
    bus.message_iter_close_container(it, &arr);
}

/* ---- Properties --------------------------------------------------------- */

static const char *const ITEM_PROPS[] = {
    "Category", "Id", "Title", "Status", "WindowId", "IconThemePath", "Menu", "ItemIsMenu", "IconName",
    "IconPixmap", "OverlayIconName", "OverlayIconPixmap", "AttentionIconName", "AttentionIconPixmap",
    "AttentionMovieName", "ToolTip", "XAyatanaLabel", "XAyatanaLabelGuide", NULL,
};
static const char *const MENU_PROPS[] = { "Version", "TextDirection", "Status", "IconThemePath", NULL };

static int known(const char *const *names, const char *name) {
    for (; *names != NULL; names++) {
        if (strcmp(*names, name) == 0) { return 1; }
    }
    return 0;
}

/* Appends the variant for a property that is in ITEM_PROPS or MENU_PROPS. */
static void put_property(DBusMessageIter *it, const char *name) {
    DBusMessageIter var, st;
    if (strcmp(name, "WindowId") == 0) {
        int32_t zero = 0;
        put_variant(it, T_INT, "i", &zero);
    } else if (strcmp(name, "Version") == 0) {
        uint32_t version = 3;
        put_variant(it, T_UINT, "u", &version);
    } else if (strcmp(name, "ItemIsMenu") == 0) {
        uint32_t no = 0;
        put_variant(it, T_BOOL, "b", &no);
    } else if (strcmp(name, "Menu") == 0) {
        const char *path = MENU_PATH;
        put_variant(it, T_PATH, "o", &path);
    } else if (strstr(name, "Pixmap") != NULL) {
        int icon = strcmp(name, "IconPixmap") == 0;
        bus.message_iter_open_container(it, T_VARIANT, "a(iiay)", &var);
        put_pixmaps(&var, icon);
        bus.message_iter_close_container(it, &var);
        if (icon) { g_icon_fetched = 1; }
    } else if (strcmp(name, "ToolTip") == 0) {
        bus.message_iter_open_container(it, T_VARIANT, "(sa(iiay)ss)", &var);
        bus.message_iter_open_container(&var, T_STRUCT, NULL, &st);
        put_str(&st, "");
        put_pixmaps(&st, 0);
        put_str(&st, "Kitsara");
        put_str(&st, g_label);
        bus.message_iter_close_container(&var, &st);
        bus.message_iter_close_container(it, &var);
    } else {
        const char *value = "";
        if (strcmp(name, "Category") == 0) { value = "Hardware"; }
        else if (strcmp(name, "Id") == 0) { value = "kitsara"; }
        else if (strcmp(name, "Title") == 0) { value = "Kitsara"; }
        else if (strcmp(name, "XAyatanaLabel") == 0) { value = g_label; }
        else if (strcmp(name, "XAyatanaLabelGuide") == 0) { value = LABEL_GUIDE; }
        else if (strcmp(name, "TextDirection") == 0) { value = "ltr"; }
        else if (strcmp(name, "Status") == 0) { value = "Active"; }
        put_variant_str(it, value);
    }
}

/* ---- Menu --------------------------------------------------------------- */

static int menu_has(int32_t id) {
    for (size_t i = 0; i < MENU_LEN; i++) {
        if (MENU[i] == id) { return 1; }
    }
    return 0;
}

/* Appends one item's a{sv}. Clients filter the names they asked for. */
static void put_item_props(DBusMessageIter *it, int32_t id) {
    DBusMessageIter dict, entry;
    char header[96];
    const char *label = NULL;
    switch (id) {
        case 0: break;
        case ITEM_HEADER:
            snprintf(header, sizeof(header), g_label[0] ? "Kitsara  %s" : "Kitsara%s", g_label);
            label = header;
            break;
        case ITEM_OPEN: label = "Open Kitsara"; break;
        case ITEM_STORAGE: label = "Free up space…"; break;
        case ITEM_ALERTS: label = "Critical alerts"; break;
        case ITEM_QUIT: label = "Quit Kitsara"; break;
        default: break;
    }
    bus.message_iter_open_container(it, T_ARRAY, "{sv}", &dict);
    if (id == 0) {
        open_entry(&dict, &entry, "children-display");
        put_variant_str(&entry, "submenu");
        bus.message_iter_close_container(&dict, &entry);
    } else if (label == NULL) {
        open_entry(&dict, &entry, "type");
        put_variant_str(&entry, "separator");
        bus.message_iter_close_container(&dict, &entry);
    } else {
        open_entry(&dict, &entry, "label");
        put_variant_str(&entry, label);
        bus.message_iter_close_container(&dict, &entry);
    }
    if (id == ITEM_HEADER) {
        uint32_t no = 0;
        open_entry(&dict, &entry, "enabled");
        put_variant(&entry, T_BOOL, "b", &no);
        bus.message_iter_close_container(&dict, &entry);
    }
    if (id == ITEM_ALERTS) {
        open_entry(&dict, &entry, "toggle-type");
        put_variant_str(&entry, "checkmark");
        bus.message_iter_close_container(&dict, &entry);
        open_entry(&dict, &entry, "toggle-state");
        put_variant(&entry, T_INT, "i", &g_alerts_enabled);
        bus.message_iter_close_container(&dict, &entry);
    }
    bus.message_iter_close_container(it, &dict);
}

/* Appends (ia{sv}av). */
static void put_layout(DBusMessageIter *it, int32_t id, int with_children) {
    DBusMessageIter st, kids, var;
    bus.message_iter_open_container(it, T_STRUCT, NULL, &st);
    put_int(&st, id);
    put_item_props(&st, id);
    bus.message_iter_open_container(&st, T_ARRAY, "v", &kids);
    if (id == 0 && with_children) {
        for (size_t i = 0; i < MENU_LEN; i++) {
            bus.message_iter_open_container(&kids, T_VARIANT, "(ia{sv}av)", &var);
            put_layout(&var, MENU[i], 0);
            bus.message_iter_close_container(&kids, &var);
        }
    }
    bus.message_iter_close_container(&st, &kids);
    bus.message_iter_close_container(it, &st);
}

static void put_group_item(DBusMessageIter *arr, int32_t id) {
    DBusMessageIter st;
    bus.message_iter_open_container(arr, T_STRUCT, NULL, &st);
    put_int(&st, id);
    put_item_props(&st, id);
    bus.message_iter_close_container(arr, &st);
}

/* ---- Signals ------------------------------------------------------------ */

static void send_and_drop(DBusMessage *msg, uint32_t *serial) {
    if (msg == NULL) { return; }
    bus.connection_send(g_conn, msg, serial);
    bus.message_unref(msg);
}

static void emit_item_signal(const char *name) {
    send_and_drop(bus.message_new_signal(ITEM_PATH, ITEM_IFACE, name), NULL);
}

static void emit_menu_item_changed(int32_t id) {
    if (g_conn == NULL || !g_registered) { return; }
    DBusMessage *sig = bus.message_new_signal(MENU_PATH, MENU_IFACE, "ItemsPropertiesUpdated");
    if (sig == NULL) { return; }
    DBusMessageIter it, arr;
    bus.message_iter_init_append(sig, &it);
    bus.message_iter_open_container(&it, T_ARRAY, "(ia{sv})", &arr);
    put_group_item(&arr, id);
    bus.message_iter_close_container(&it, &arr);
    bus.message_iter_open_container(&it, T_ARRAY, "(ias)", &arr);
    bus.message_iter_close_container(&it, &arr);
    send_and_drop(sig, NULL);
}

/* ---- Registration ------------------------------------------------------- */

static void register_item(void) {
    g_registered = 0;
    g_host = 0;
    DBusMessage *msg = bus.message_new_method_call(WATCHER, WATCHER_PATH, WATCHER, "RegisterStatusNotifierItem");
    if (msg == NULL) { return; }
    DBusMessageIter it;
    bus.message_iter_init_append(msg, &it);
    put_str(&it, g_name);
    bus.message_set_auto_start(msg, 0);
    send_and_drop(msg, &g_register_serial);
}

static void query_host(void) {
    DBusMessage *msg = bus.message_new_method_call(WATCHER, WATCHER_PATH, PROPS_IFACE, "Get");
    if (msg == NULL) { return; }
    DBusMessageIter it;
    bus.message_iter_init_append(msg, &it);
    put_str(&it, WATCHER);
    put_str(&it, "IsStatusNotifierHostRegistered");
    bus.message_set_auto_start(msg, 0);
    send_and_drop(msg, &g_host_serial);
}

/* ---- Incoming ----------------------------------------------------------- */

static const char ITEM_XML[] =
    "<node><interface name=\"" ITEM_IFACE "\">"
    "<property name=\"Category\" type=\"s\" access=\"read\"/>"
    "<property name=\"Id\" type=\"s\" access=\"read\"/>"
    "<property name=\"Title\" type=\"s\" access=\"read\"/>"
    "<property name=\"Status\" type=\"s\" access=\"read\"/>"
    "<property name=\"WindowId\" type=\"i\" access=\"read\"/>"
    "<property name=\"IconThemePath\" type=\"s\" access=\"read\"/>"
    "<property name=\"Menu\" type=\"o\" access=\"read\"/>"
    "<property name=\"ItemIsMenu\" type=\"b\" access=\"read\"/>"
    "<property name=\"IconName\" type=\"s\" access=\"read\"/>"
    "<property name=\"IconPixmap\" type=\"a(iiay)\" access=\"read\"/>"
    "<property name=\"OverlayIconName\" type=\"s\" access=\"read\"/>"
    "<property name=\"OverlayIconPixmap\" type=\"a(iiay)\" access=\"read\"/>"
    "<property name=\"AttentionIconName\" type=\"s\" access=\"read\"/>"
    "<property name=\"AttentionIconPixmap\" type=\"a(iiay)\" access=\"read\"/>"
    "<property name=\"AttentionMovieName\" type=\"s\" access=\"read\"/>"
    "<property name=\"ToolTip\" type=\"(sa(iiay)ss)\" access=\"read\"/>"
    "<property name=\"XAyatanaLabel\" type=\"s\" access=\"read\"/>"
    "<property name=\"XAyatanaLabelGuide\" type=\"s\" access=\"read\"/>"
    "<method name=\"Activate\"><arg name=\"x\" type=\"i\" direction=\"in\"/><arg name=\"y\" type=\"i\" direction=\"in\"/></method>"
    "<method name=\"SecondaryActivate\"><arg name=\"x\" type=\"i\" direction=\"in\"/><arg name=\"y\" type=\"i\" direction=\"in\"/></method>"
    "<method name=\"ContextMenu\"><arg name=\"x\" type=\"i\" direction=\"in\"/><arg name=\"y\" type=\"i\" direction=\"in\"/></method>"
    "<method name=\"Scroll\"><arg name=\"delta\" type=\"i\" direction=\"in\"/><arg name=\"orientation\" type=\"s\" direction=\"in\"/></method>"
    "<signal name=\"NewIcon\"/><signal name=\"NewToolTip\"/>"
    "<signal name=\"XAyatanaNewLabel\"><arg name=\"label\" type=\"s\"/><arg name=\"guide\" type=\"s\"/></signal>"
    "</interface></node>";

static const char MENU_XML[] =
    "<node><interface name=\"" MENU_IFACE "\">"
    "<property name=\"Version\" type=\"u\" access=\"read\"/>"
    "<property name=\"TextDirection\" type=\"s\" access=\"read\"/>"
    "<property name=\"Status\" type=\"s\" access=\"read\"/>"
    "<property name=\"IconThemePath\" type=\"s\" access=\"read\"/>"
    "<method name=\"GetLayout\"><arg name=\"parentId\" type=\"i\" direction=\"in\"/><arg name=\"recursionDepth\" type=\"i\" direction=\"in\"/>"
    "<arg name=\"propertyNames\" type=\"as\" direction=\"in\"/><arg name=\"revision\" type=\"u\" direction=\"out\"/>"
    "<arg name=\"layout\" type=\"(ia{sv}av)\" direction=\"out\"/></method>"
    "<method name=\"GetGroupProperties\"><arg name=\"ids\" type=\"ai\" direction=\"in\"/><arg name=\"propertyNames\" type=\"as\" direction=\"in\"/>"
    "<arg name=\"properties\" type=\"a(ia{sv})\" direction=\"out\"/></method>"
    "<method name=\"Event\"><arg name=\"id\" type=\"i\" direction=\"in\"/><arg name=\"eventId\" type=\"s\" direction=\"in\"/>"
    "<arg name=\"data\" type=\"v\" direction=\"in\"/><arg name=\"timestamp\" type=\"u\" direction=\"in\"/></method>"
    "<method name=\"EventGroup\"><arg name=\"events\" type=\"a(isvu)\" direction=\"in\"/><arg name=\"idErrors\" type=\"ai\" direction=\"out\"/></method>"
    "<method name=\"AboutToShow\"><arg name=\"id\" type=\"i\" direction=\"in\"/><arg name=\"needUpdate\" type=\"b\" direction=\"out\"/></method>"
    "<method name=\"AboutToShowGroup\"><arg name=\"ids\" type=\"ai\" direction=\"in\"/><arg name=\"updatesNeeded\" type=\"ai\" direction=\"out\"/>"
    "<arg name=\"idErrors\" type=\"ai\" direction=\"out\"/></method>"
    "<signal name=\"ItemsPropertiesUpdated\"><arg name=\"updatedProps\" type=\"a(ia{sv})\"/><arg name=\"removedProps\" type=\"a(ias)\"/></signal>"
    "<signal name=\"LayoutUpdated\"><arg name=\"revision\" type=\"u\"/><arg name=\"parent\" type=\"i\"/></signal>"
    "</interface></node>";

/* Read one argument and advance; the peer controls the types, so they are always checked. */
static int take(DBusMessageIter *it, int type, void *out) {
    if (bus.message_iter_get_arg_type(it) != type) { return 0; }
    bus.message_iter_get_basic(it, out);
    bus.message_iter_next(it);
    return 1;
}

static void menu_event(DBusMessageIter *args) {
    int32_t id = 0;
    const char *event = NULL;
    if (!take(args, T_INT, &id) || !take(args, T_STRING, &event)) { return; }
    if (strcmp(event, "clicked") != 0 || id < ITEM_QUIT || id > ITEM_ALERTS) { return; }
    if (id == ITEM_ALERTS) { ks_menubar_toggle_alerts(); }
    g_pending = id;
}

static void put_empty_ints(DBusMessageIter *out) {
    DBusMessageIter arr;
    bus.message_iter_open_container(out, T_ARRAY, "i", &arr);
    bus.message_iter_close_container(out, &arr);
}

/* Fills `out` for a dbusmenu call. Returns 0 when the call is unknown or malformed. */
static int menu_call(const char *member, int has_args, DBusMessageIter *args, DBusMessageIter *out) {
    DBusMessageIter arr, sub;
    if (strcmp(member, "GetLayout") == 0) {
        int32_t parent = 0, depth = -1;
        if (!has_args || !take(args, T_INT, &parent) || !take(args, T_INT, &depth)) { return 0; }
        if (parent != 0 && !menu_has(parent)) { return 0; }
        put_uint(out, 1);
        put_layout(out, parent, depth != 0);
        return 1;
    }
    if (strcmp(member, "GetGroupProperties") == 0) {
        if (!has_args || bus.message_iter_get_arg_type(args) != T_ARRAY) { return 0; }
        bus.message_iter_recurse(args, &sub);
        int32_t id = 0;
        int any = 0;
        bus.message_iter_open_container(out, T_ARRAY, "(ia{sv})", &arr);
        while (take(&sub, T_INT, &id)) {
            any = 1;
            if (id == 0 || menu_has(id)) { put_group_item(&arr, id); }
        }
        for (size_t i = 0; !any && i < MENU_LEN; i++) { put_group_item(&arr, MENU[i]); }
        bus.message_iter_close_container(out, &arr);
        return 1;
    }
    if (strcmp(member, "Event") == 0) {
        if (has_args) { menu_event(args); }
        return 1;
    }
    if (strcmp(member, "EventGroup") == 0) {
        if (!has_args || bus.message_iter_get_arg_type(args) != T_ARRAY) { return 0; }
        bus.message_iter_recurse(args, &arr);
        while (bus.message_iter_get_arg_type(&arr) == T_STRUCT) {
            bus.message_iter_recurse(&arr, &sub);
            menu_event(&sub);
            bus.message_iter_next(&arr);
        }
        put_empty_ints(out);
        return 1;
    }
    if (strcmp(member, "AboutToShow") == 0) {
        put_bool(out, 0);
        return 1;
    }
    if (strcmp(member, "AboutToShowGroup") == 0) {
        put_empty_ints(out);
        put_empty_ints(out);
        return 1;
    }
    return 0;
}

static int props_call(const char *member, int has_args, DBusMessageIter *args, DBusMessageIter *out) {
    const char *iface = NULL;
    if (!has_args || !take(args, T_STRING, &iface)) { return 0; }
    const char *const *names = strcmp(iface, ITEM_IFACE) == 0 ? ITEM_PROPS
                             : strcmp(iface, MENU_IFACE) == 0 ? MENU_PROPS : NULL;
    if (names == NULL) { return 0; }
    if (strcmp(member, "Get") == 0) {
        const char *name = NULL;
        if (!take(args, T_STRING, &name) || !known(names, name)) { return 0; }
        /* dbusmenu has its own Status vocabulary. */
        if (names == MENU_PROPS && strcmp(name, "Status") == 0) { put_variant_str(out, "normal"); }
        else { put_property(out, name); }
        return 1;
    }
    if (strcmp(member, "GetAll") == 0) {
        DBusMessageIter dict, entry;
        bus.message_iter_open_container(out, T_ARRAY, "{sv}", &dict);
        for (; *names != NULL; names++) {
            open_entry(&dict, &entry, *names);
            if (strcmp(iface, MENU_IFACE) == 0 && strcmp(*names, "Status") == 0) { put_variant_str(&entry, "normal"); }
            else { put_property(&entry, *names); }
            bus.message_iter_close_container(&dict, &entry);
        }
        bus.message_iter_close_container(out, &dict);
        return 1;
    }
    return 0;
}

static void handle_call(DBusMessage *msg) {
    const char *path = bus.message_get_path(msg);
    const char *iface = bus.message_get_interface(msg);
    const char *member = bus.message_get_member(msg);
    if (path == NULL || member == NULL) { return; }
    if (iface == NULL) { iface = ""; }
    int on_item = strcmp(path, ITEM_PATH) == 0;
    int on_menu = strcmp(path, MENU_PATH) == 0;
    DBusMessage *reply = bus.message_new_method_return(msg);
    if (reply == NULL) { return; }
    DBusMessageIter args, out;
    int has_args = bus.message_iter_init(msg, &args) != 0;
    bus.message_iter_init_append(reply, &out);
    int ok = 0;
    if (strcmp(iface, "org.freedesktop.DBus.Introspectable") == 0 && strcmp(member, "Introspect") == 0) {
        put_str(&out, on_item ? ITEM_XML : on_menu ? MENU_XML
                    : "<node><node name=\"StatusNotifierItem\"/><node name=\"MenuBar\"/></node>");
        ok = 1;
    } else if (strcmp(iface, "org.freedesktop.DBus.Peer") == 0 && strcmp(member, "Ping") == 0) {
        ok = 1;
    } else if (strcmp(iface, PROPS_IFACE) == 0 && (on_item || on_menu)) {
        ok = props_call(member, has_args, &args, &out);
    } else if (on_menu) {
        ok = menu_call(member, has_args, &args, &out);
    } else if (on_item) {
        if (strcmp(member, "Activate") == 0) {
            g_pending = 1;
            ok = 1;
        } else {
            ok = strcmp(member, "SecondaryActivate") == 0 || strcmp(member, "ContextMenu") == 0 ||
                 strcmp(member, "Scroll") == 0;
        }
    }
    if (!ok) {
        bus.message_unref(reply);
        reply = bus.message_new_error(msg, "org.freedesktop.DBus.Error.InvalidArgs", "Unsupported call");
    }
    if (reply != NULL && bus.message_get_no_reply(msg)) {
        bus.message_unref(reply);
        return;
    }
    send_and_drop(reply, NULL);
}

static void handle_reply(DBusMessage *msg, int failed) {
    uint32_t serial = bus.message_get_reply_serial(msg);
    if (serial == 0) { return; }
    if (serial == g_register_serial) {
        g_register_serial = 0;
        g_registered = !failed;
        if (g_registered) { query_host(); }
    } else if (serial == g_host_serial) {
        g_host_serial = 0;
        DBusMessageIter it, var;
        uint32_t yes = 0;
        if (!failed && bus.message_iter_init(msg, &it) && bus.message_iter_get_arg_type(&it) == T_VARIANT) {
            bus.message_iter_recurse(&it, &var);
            take(&var, T_BOOL, &yes);
        }
        g_host = yes != 0;
    }
}

static void handle_signal(DBusMessage *msg) {
    const char *member = bus.message_get_member(msg);
    if (member == NULL) { return; }
    if (strcmp(member, "NameOwnerChanged") == 0) {
        DBusMessageIter it;
        const char *name = NULL, *before = NULL, *after = NULL;
        if (!bus.message_iter_init(msg, &it) || !take(&it, T_STRING, &name) || !take(&it, T_STRING, &before) ||
            !take(&it, T_STRING, &after) || strcmp(name, WATCHER) != 0) { return; }
        if (after[0] != '\0') {
            register_item();
        } else {
            g_registered = 0;
            g_host = 0;
        }
    } else if (g_registered && (strcmp(member, "StatusNotifierHostRegistered") == 0 ||
                                strcmp(member, "StatusNotifierHostUnregistered") == 0)) {
        query_host();
    }
}

/* ---- Platform interface ------------------------------------------------- */

/* Without this check libdbus would try to start a bus of its own through dbus-launch. */
static int session_bus_exists(void) {
    const char *address = getenv("DBUS_SESSION_BUS_ADDRESS");
    if (address != NULL && address[0] != '\0') { return 1; }
    const char *runtime = getenv("XDG_RUNTIME_DIR");
    if (runtime == NULL || runtime[0] == '\0') { return 0; }
    char path[512];
    struct stat st;
    snprintf(path, sizeof(path), "%s/bus", runtime);
    return stat(path, &st) == 0 && S_ISSOCK(st.st_mode);
}

int32_t ks_menubar_init(void) {
    if (g_conn != NULL) { return 1; }
    if (!session_bus_exists() || bus_load() != 1) { return 0; }
    g_conn = bus.bus_get_private(BUS_SESSION, NULL);
    if (g_conn == NULL) { return 0; }
    bus.connection_set_exit_on_disconnect(g_conn, 0);
    snprintf(g_name, sizeof(g_name), "org.kde.StatusNotifierItem-%ld-1", (long)getpid());
    bus.bus_request_name(g_conn, g_name, NAME_DO_NOT_QUEUE, NULL);
    /* Panels start late and restart, so the item registers again whenever a watcher appears. */
    bus.bus_add_match(g_conn, "type='signal',sender='org.freedesktop.DBus',interface='org.freedesktop.DBus',"
                              "member='NameOwnerChanged',arg0='" WATCHER "'", NULL);
    bus.bus_add_match(g_conn, "type='signal',sender='" WATCHER "',interface='" WATCHER "'", NULL);
    register_item();
    return 1;
}

void ks_menubar_destroy(void) {
    if (g_conn == NULL) { return; }
    if (bus.connection_get_is_connected(g_conn)) { bus.connection_flush(g_conn); }
    bus.connection_close(g_conn);
    bus.connection_unref(g_conn);
    g_conn = NULL;
    g_registered = 0;
    g_host = 0;
    g_pending = 0;
    g_icon_fetched = 1;
}

int32_t ks_menubar_available(void) { return g_conn != NULL && g_registered && g_host ? 1 : 0; }

void ks_menubar_set_title(const uint8_t *ptr, uint64_t len, uint8_t r, uint8_t g, uint8_t b, uint8_t a) {
    /* The protocol has no text colour; the status dot in the text and the icon carry the state. */
    (void)r; (void)g; (void)b; (void)a;
    if (ptr == NULL || len >= sizeof(g_label) || !utf8_ok(ptr, (size_t)len)) { return; }
    if (strlen(g_label) == len && memcmp(g_label, ptr, (size_t)len) == 0) { return; }
    memcpy(g_label, ptr, (size_t)len);
    g_label[len] = '\0';
    if (g_conn == NULL || !g_registered) { return; }
    emit_item_signal("NewToolTip");
    DBusMessage *sig = bus.message_new_signal(ITEM_PATH, ITEM_IFACE, "XAyatanaNewLabel");
    if (sig != NULL) {
        DBusMessageIter it;
        bus.message_iter_init_append(sig, &it);
        put_str(&it, g_label);
        put_str(&it, LABEL_GUIDE);
        send_and_drop(sig, NULL);
    }
    emit_menu_item_changed(ITEM_HEADER);
}

void ks_menubar_set_icon(int32_t set, int32_t frame) {
    int new_set = set != g_icon_set;
    g_icon_set = set;
    g_icon_frame = frame;
    if (g_conn == NULL || !g_registered) { return; }
    /* Each frame costs the panel a 5 KB read, so a new one waits until the last was collected.
     * A set change (a new thermal state) always goes out, and so does a frame after 1 s. */
    uint64_t now = now_ms();
    if (!new_set && !g_icon_fetched && now - g_icon_sent_ms < 1000u) { return; }
    g_icon_fetched = 0;
    g_icon_sent_ms = now;
    emit_item_signal("NewIcon");
}

int32_t ks_menubar_alerts_enabled(void) { return g_alerts_enabled; }

int32_t ks_menubar_toggle_alerts(void) {
    g_alerts_enabled = g_alerts_enabled ? 0 : 1;
    emit_menu_item_changed(ITEM_ALERTS);
    return g_alerts_enabled;
}

int32_t ks_menubar_poll(void) {
    if (g_conn == NULL) { return 0; }
    bus.connection_read_write(g_conn, 0);
    DBusMessage *msg;
    /* Stops at the first action so that two quick clicks are not merged into one. */
    while (g_pending == 0 && (msg = bus.connection_pop_message(g_conn)) != NULL) {
        switch (bus.message_get_type(msg)) {
            case MSG_CALL: handle_call(msg); break;
            case MSG_RETURN: handle_reply(msg, 0); break;
            case MSG_ERROR: handle_reply(msg, 1); break;
            case MSG_SIGNAL: handle_signal(msg); break;
            default: break;
        }
        bus.message_unref(msg);
    }
    int32_t action = g_pending;
    g_pending = 0;
    if (!bus.connection_get_is_connected(g_conn)) { ks_menubar_destroy(); }
    else { bus.connection_read_write(g_conn, 0); }
    return action;
}
