/* Stop one selected atomic rename in the test daemon, outside Ori. */
#include "pause.h"

static void match_publication(const char *destination, int after) {
    if (after != (getenv("ORI_TEST_RENAME_AFTER") != NULL)) return;
    const char *armed = getenv("ORI_TEST_RENAME_ARM");
    const char *name = getenv("ORI_TEST_RENAME_NAME");
    if (!armed || !name) return;
    const char *base = strrchr(destination, '/');
    if (strcmp(base ? base + 1 : destination, name) || access(armed, F_OK)) return;
    static atomic_int used = 0;
    if (atomic_exchange(&used, 1)) return;
    await_release();
}

static void pause_publication(const char *destination, int after) {
    int saved_errno = errno;
    match_publication(destination, after);
    errno = saved_errno;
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
