/* Hold the first read of a selected stored artifact before indexing its bytes. */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

#ifdef __APPLE__
#define WRAP(fn) ori_test_##fn
#define ORIGINAL(fn) fn
#define INSTALL(fn) static const struct { const void *replacement, *original; } hook_##fn \
    __attribute__((used, section("__DATA,__interpose"))) = {(const void *)&WRAP(fn), (const void *)&fn};
#else
#include <dlfcn.h>
#define WRAP(fn) fn
#define ORIGINAL(fn) ((__typeof__(&fn))dlsym(RTLD_NEXT, #fn))
#define INSTALL(fn)
#endif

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

    const char *entered = getenv("ORI_TEST_RENAME_ENTERED");
    const char *release = getenv("ORI_TEST_RENAME_RELEASE");
    if (!entered || !release) abort();
    int marker = open(entered, O_CREAT | O_EXCL | O_WRONLY, 0600);
    if (marker == -1 || close(marker)) abort();
    const struct timespec interval = {.tv_sec = 0, .tv_nsec = 10000000};
    while (access(release, F_OK)) {
        if (errno != ENOENT) abort();
        nanosleep(&interval, NULL);
    }
}

ssize_t WRAP(read)(int fd, void *buffer, size_t size) {
    int saved_errno = errno;
    pause_indexing(fd);
    errno = saved_errno;
    return ORIGINAL(read)(fd, buffer, size);
}
INSTALL(read)
