#include "pause-rename.c"
#include <sys/stat.h>

static const char *stage(const char *path) {
    return strstr(path, "/.ori-ledger-meta-");
}

#ifndef __APPLE__
int WRAP(fsync)(int fd) {
    char link[64], path[4096];
    struct stat stat;
    snprintf(link, sizeof(link), "/proc/self/fd/%d", fd);
    ssize_t size = readlink(link, path, sizeof(path) - 1);
    if (size >= 0 && fstat(fd, &stat) == 0 && S_ISDIR(stat.st_mode)) {
        path[size] = '\0';
        if (stage(path)) pause_publication("before-metadata", 0);
    }
    return ORIGINAL(fsync)(fd);
}
INSTALL(fsync)
#endif

int WRAP(unlink)(const char *path) {
    if (stage(path)) pause_publication("after-metadata", 0);
    return ORIGINAL(unlink)(path);
}
INSTALL(unlink)

int WRAP(rmdir)(const char *path) {
    if (stage(path)) pause_publication("after-metadata", 0);
    return ORIGINAL(rmdir)(path);
}
INSTALL(rmdir)
