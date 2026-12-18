/* Park a selected database header write or subsequent read during registration. */
#include "pause-rename.c"
#include <limits.h>
#include <stdarg.h>
#include <sys/stat.h>

static void pause_file(int fd) {
    char path[PATH_MAX];
#ifdef __APPLE__
    if (fcntl(fd, F_GETPATH, path) != 0) return;
#else
    char link[64];
    snprintf(link, sizeof(link), "/proc/self/fd/%d", fd);
    ssize_t n = readlink(link, path, sizeof(path) - 1);
    if (n < 0) return;
    path[n] = 0;
#endif
    const char *wal = getenv("ORI_TEST_WAL_PATH");
    if (wal) {
        struct stat stat;
        if (strcmp(path, wal) || fstat(fd, &stat) || stat.st_size != 32) return;
    }
    pause_publication(path, 0);
}

int WRAP(fsync)(int fd) {
    pause_file(fd);
    return ORIGINAL(fsync)(fd);
}
INSTALL(fsync)

#ifndef __APPLE__
int WRAP(fdatasync)(int fd) {
    pause_file(fd);
    return ORIGINAL(fdatasync)(fd);
}
INSTALL(fdatasync)
#endif

static int mode_for_open(const char *path, int flags, va_list args) {
    const char *watch = getenv("ORI_TEST_HEADER_OPEN");
    if (watch && !strcmp(path, watch) && (flags & O_ACCMODE) == O_RDONLY)
        pause_publication("validate-first-frame", 0);
    if ((flags & O_CREAT)
#ifdef O_TMPFILE
        || (flags & O_TMPFILE) == O_TMPFILE
#endif
    ) return va_arg(args, int);
    return 0;
}

int WRAP(open)(const char *path, int flags, ...) {
    va_list args;
    va_start(args, flags);
    int mode = mode_for_open(path, flags, args);
    va_end(args);
    return ORIGINAL(open)(path, flags, mode);
}
INSTALL(open)

#if defined(__linux__) && defined(__GLIBC__)
int WRAP(open64)(const char *path, int flags, ...) {
    va_list args;
    va_start(args, flags);
    int mode = mode_for_open(path, flags, args);
    va_end(args);
    return ORIGINAL(open64)(path, flags, mode);
}
INSTALL(open64)
#endif
