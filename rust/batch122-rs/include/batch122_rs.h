/* C API of the Rust port of batch122 (hdcache). */
#ifndef BATCH122_RS_H
#define BATCH122_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
typedef struct param_disk_struct disk_t;

disk_t *(*rust_anything_new_diskcache(void))(disk_t *, unsigned int);
int (*rust_anything_cache_pread_aux(void))(disk_t *, void *, unsigned int, uint64_t, unsigned int);

#endif /* BATCH122_RS_H */
