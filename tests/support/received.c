/* Record the bytes received on each loopback connection in the private test daemon. */
#include "pause.h"
#include <netinet/in.h>
#include <sys/socket.h>

ssize_t WRAP(recv)(int fd, void *buffer, size_t size, int flags) {
    ssize_t count = ORIGINAL(recv)(fd, buffer, size, flags);
    if (count <= 0) return count;
    int saved_errno = errno;
    const char *directory = getenv("ORI_TEST_RECEIVED");
    if (directory && !access(directory, F_OK)) {
        struct sockaddr_in address;
        socklen_t length = sizeof(address);
        if (getpeername(fd, (struct sockaddr *)&address, &length) || address.sin_family != AF_INET) {
            errno = saved_errno;
            return count;
        }
        char path[PATH_MAX];
        if (snprintf(path, sizeof(path), "%s/%u", directory, ntohs(address.sin_port)) >= sizeof(path)) abort();
        int file = open(path, O_CREAT | O_APPEND | O_WRONLY, 0600);
        if (file < 0 || write(file, buffer, count) != count || close(file)) abort();
    }
    errno = saved_errno;
    return count;
}
INSTALL(recv)
