#pragma once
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

#ifndef RELEASE_SECONDS
#define RELEASE_SECONDS 60
#endif

static void await_release(void) {
    const char *entered = getenv("ORI_TEST_RENAME_ENTERED");
    const char *release = getenv("ORI_TEST_RENAME_RELEASE");
    if (!entered || !release) abort();
    int marker = open(entered, O_CREAT | O_EXCL | O_WRONLY, 0600);
    if (marker == -1 || close(marker)) abort();
    const struct timespec interval = {.tv_nsec = 10000000};
    struct timespec start, now;
    if (clock_gettime(CLOCK_MONOTONIC, &start)) abort();
    while (access(release, F_OK)) {
        if (errno != ENOENT || clock_gettime(CLOCK_MONOTONIC, &now)) abort();
        if (now.tv_sec - start.tv_sec >= RELEASE_SECONDS) _exit(98);
        nanosleep(&interval, NULL);
    }
}
