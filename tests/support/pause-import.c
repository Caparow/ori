#include "pause-rename.c"
#include <sys/stat.h>

int WRAP(mkdirat)(int fd, const char *path, mode_t mode) {
    if (!strncmp(path, ".import-", 8)) pause_publication("prepare", 0);
    return ORIGINAL(mkdirat)(fd, path, mode);
}
INSTALL(mkdirat)

int WRAP(linkat)(int from_fd, const char *from, int to_fd, const char *to, int flags) {
    pause_publication(to, 0);
    int result = ORIGINAL(linkat)(from_fd, from, to_fd, to, flags);
    if (!result && getenv("ORI_TEST_IMPORT_CRASH") && !access(getenv("ORI_TEST_RENAME_ENTERED"), F_OK)) _exit(99);
    return result;
}
INSTALL(linkat)

#include "received.c"
