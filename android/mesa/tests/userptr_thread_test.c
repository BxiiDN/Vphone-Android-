/* Tests tu_kgsl_userptr.h (patch 0010) on the build machine, against the rule KGSL of msm-4.19
 * applies to a host pointer: refused with EINVAL where the calling task has the mapped file open
 * (kgsl.c: kgsl_setup_dmabuf_useraddr). Run by android/scripts/test-turnip-userptr.sh. */
#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif
#include <assert.h>
#include <dirent.h>
#include <poll.h>
#include <stdio.h>
#include <sys/mman.h>
#include <sys/stat.h>

#include "tu_kgsl_userptr.h"

struct ask {
   const unsigned char *at;
   struct stat file;
   int open_files;
   unsigned char read;
};

/* The kernel's rule, as far as user space can play it. `fd` stands for the KGSL device. */
static int import_4_19(int fd, void *data)
{
   struct ask *a = data;
   struct stat st;
   if (fstat(fd, &st)) /* the one descriptor that must stay */
      return -1;
   a->open_files = 0;
   for (int i = 0; i < 4096; i++) {
      if (syscall(__NR_fcntl, i, F_GETFD) < 0)
         continue;
      a->open_files++;
      if (!fstat(i, &st) && st.st_dev == a->file.st_dev && st.st_ino == a->file.st_ino) {
         errno = EINVAL;
         return -1;
      }
   }
   a->read = *a->at; /* the same address space */
   return 0;
}

static int count_open(void)
{
   int n = 0;
   for (int i = 0; i < 4096; i++)
      n += fcntl(i, F_GETFD) >= 0;
   return n;
}

static void handler(int sig) { (void) sig; assert(!"a signal was handled on the thread"); }

int main(void)
{
   int kgsl = open("/dev/null", O_RDWR | O_CLOEXEC);
   int ram = memfd_create("ram", MFD_CLOEXEC);
   assert(kgsl >= 0 && ram >= 0 && !ftruncate(ram, 1 << 20));
   unsigned char *map = mmap(NULL, 1 << 20, PROT_READ | PROT_WRITE, MAP_SHARED, ram, 0);
   assert(map != MAP_FAILED);
   for (int i = 0; i < 300; i++) /* more than one getdents64 buffer */
      assert(open("/dev/null", O_RDONLY | O_CLOEXEC) >= 0);
   int ends[2];
   assert(!pipe(ends));

   struct ask a = { .at = map + 4096 };
   assert(!fstat(ram, &a.file));
   map[4096] = 7;
   const int before = count_open();

   assert(import_4_19(kgsl, &a) == -1 && errno == EINVAL); /* as on the Pad 6 */

   struct tu_files_thread *t = tu_files_thread_create(kgsl);
   assert(t);
   assert(tu_files_thread_call(t, import_4_19, &a) == 0);
   assert(a.open_files == 1 && a.read == 7);
   assert(count_open() == before); /* nobody else lost a file */

   /* Files opened later are not seen, and one the process closes is closed. */
   int later = memfd_create("later", MFD_CLOEXEC);
   assert(!ftruncate(later, 4096));
   struct ask b = { .at = mmap(NULL, 4096, PROT_READ | PROT_WRITE, MAP_SHARED, later, 0) };
   assert(!fstat(later, &b.file) && tu_files_thread_call(t, import_4_19, &b) == 0);
   close(ends[1]);
   struct pollfd p = { .fd = ends[0], .events = POLLIN };
   assert(poll(&p, 1, 2000) == 1 && (p.revents & POLLHUP));

   /* Its errors reach the caller, and no signal runs a handler on it. */
   struct ask c = { .at = map };
   assert(!fstat(kgsl, &c.file));
   errno = 0;
   assert(tu_files_thread_call(t, import_4_19, &c) == -1 && errno == EINVAL);
   signal(SIGUSR1, handler);
   pthread_kill(t->thread, SIGUSR1);
   for (int i = 0; i < 20; i++)
      assert(tu_files_thread_call(t, import_4_19, &c) == -1);
   tu_files_thread_destroy(t);
   assert(count_open() == before); /* less the pipe's end, plus `later` */

   puts("userptr_thread_test: ok");
   return 0;
}
