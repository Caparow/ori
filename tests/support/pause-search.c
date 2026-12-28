/* Hold the first read of a selected stored artifact before indexing its bytes. */
#include "pause.h"

static void pause_indexing(int fd) {
    static atomic_int used = 0;
    if (atomic_load(&used)) return;
    const char *armed = getenv("ORI_TEST_RENAME_ARM");
    const char *name = getenv("ORI_TEST_RENAME_NAME");
    if (!armed || !name || access(armed, F_OK)) return;

    /* Rustix can open files by direct syscall. Inspect the descriptor at the first libc read. */
    char path[PATH_MAX];
#ifdef __APPLE__
    if (fcntl(fd, F_GETPATH, path) == -1) return;
#else
    char link[sizeof("/proc/self/fd/") + sizeof(int) * 3];
    snprintf(link, sizeof(link), "/proc/self/fd/%d", fd);
    ssize_t length = readlink(link, path, sizeof(path) - 1);
    if (length == -1) return;
    path[length] = '\0';
#endif
    const char *base = strrchr(path, '/');
    if (strcmp(base ? base + 1 : path, name) || atomic_exchange(&used, 1)) return;

    await_release();
}

ssize_t WRAP(read)(int fd, void *buffer, size_t size) {
    int saved_errno = errno;
    pause_indexing(fd);
    errno = saved_errno;
    return ORIGINAL(read)(fd, buffer, size);
}
INSTALL(read)
