/* Stop one selected atomic rename in the test daemon, outside Ori. */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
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

static void pause_publication(const char *destination, int after) {
    if (after != (getenv("ORI_TEST_RENAME_AFTER") != NULL)) return;
    const char *armed = getenv("ORI_TEST_RENAME_ARM");
    const char *name = getenv("ORI_TEST_RENAME_NAME");
    if (!armed || !name) return;
    const char *base = strrchr(destination, '/');
    if (strcmp(base ? base + 1 : destination, name) || access(armed, F_OK)) return;
    static atomic_int used = 0;
    if (atomic_exchange(&used, 1)) return;
    const char *entered = getenv("ORI_TEST_RENAME_ENTERED");
    const char *release = getenv("ORI_TEST_RENAME_RELEASE");
    if (!entered || !release) abort();
    int fd = open(entered, O_CREAT | O_EXCL | O_WRONLY, 0600);
    if (fd == -1 || close(fd)) abort();
    const struct timespec interval = {.tv_sec = 0, .tv_nsec = 10000000};
    while (access(release, F_OK)) {
        if (errno != ENOENT) abort();
        nanosleep(&interval, NULL);
    }
}

int WRAP(rename)(const char *from, const char *to) {
    pause_publication(to, 0);
    int result = ORIGINAL(rename)(from, to);
    if (!result) pause_publication(to, 1);
    return result;
}
INSTALL(rename)

int WRAP(renameat)(int from_fd, const char *from, int to_fd, const char *to) {
    pause_publication(to, 0);
    int result = ORIGINAL(renameat)(from_fd, from, to_fd, to);
    if (!result) pause_publication(to, 1);
    return result;
}
INSTALL(renameat)

#ifdef __APPLE__
int WRAP(renamex_np)(const char *from, const char *to, unsigned int flags) {
    pause_publication(to, 0);
    int result = ORIGINAL(renamex_np)(from, to, flags);
    if (!result) pause_publication(to, 1);
    return result;
}
INSTALL(renamex_np)
int WRAP(renameatx_np)(int from_fd, const char *from, int to_fd, const char *to, unsigned int flags) {
    pause_publication(to, 0);
    int result = ORIGINAL(renameatx_np)(from_fd, from, to_fd, to, flags);
    if (!result) pause_publication(to, 1);
    return result;
}
INSTALL(renameatx_np)
#endif
