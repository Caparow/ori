#include "pause-rename.c"

int WRAP(linkat)(int from_fd, const char *from, int to_fd, const char *to, int flags) {
    pause_publication(to, 0);
    int result = ORIGINAL(linkat)(from_fd, from, to_fd, to, flags);
    if (!result && getenv("ORI_TEST_IMPORT_CRASH") && !access(getenv("ORI_TEST_RENAME_ENTERED"), F_OK)) _exit(99);
    return result;
}
INSTALL(linkat)
