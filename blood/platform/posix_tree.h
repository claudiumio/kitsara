#ifndef KITSARA_POSIX_TREE_H
#define KITSARA_POSIX_TREE_H

/* Helpers shared by linux.c and macos.m, kept to plain POSIX. */

#include <dirent.h>
#include <errno.h>
#include <limits.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>

/* Raises `newest` to the latest modification or status change under `path`. A folder's own
 * times do not move when a file deeper inside is written, so every entry counts. Returns -1
 * when part of the tree could not be read. */
static int ks_tree_newest_walk(const char *path, int depth, int64_t *newest) {
    if (depth > 64) { return -1; }
    struct stat st;
    if (lstat(path, &st) != 0) { return (depth > 0 && errno == ENOENT) ? 0 : -1; }
    if ((int64_t)st.st_mtime > *newest) { *newest = (int64_t)st.st_mtime; }
    if ((int64_t)st.st_ctime > *newest) { *newest = (int64_t)st.st_ctime; }
    if (!S_ISDIR(st.st_mode)) { return 0; }
    DIR *dir = opendir(path);
    if (dir == NULL) { return -1; }
    int result = 0;
    for (;;) {
        errno = 0;
        struct dirent *ent = readdir(dir);
        if (ent == NULL) {
            if (errno != 0) { result = -1; }
            break;
        }
        if (strcmp(ent->d_name, ".") == 0 || strcmp(ent->d_name, "..") == 0) { continue; }
        char child[PATH_MAX];
        int n = snprintf(child, sizeof(child), "%s/%s", path, ent->d_name);
        if (n <= 0 || (size_t)n >= sizeof(child) || ks_tree_newest_walk(child, depth + 1, newest) != 0) {
            result = -1;
            break;
        }
    }
    closedir(dir);
    return result;
}

static int64_t ks_tree_newest(const uint8_t *path, uint64_t len) {
    if (path == NULL || len == 0 || len >= PATH_MAX) { return -1; }
    char value[PATH_MAX];
    memcpy(value, path, (size_t)len);
    value[len] = '\0';
    int64_t newest = 0;
    return ks_tree_newest_walk(value, 0, &newest) == 0 ? newest : -1;
}

#endif
