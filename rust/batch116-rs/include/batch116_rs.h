/* C API of the Rust port of batch116 (intrf). */
#ifndef BATCH116_RS_H
#define BATCH116_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;

int (*rust_anything_screen_buffer_add(void))(const char *, const void *);
void (*rust_anything_screen_buffer_reset(void))(void);
void (*rust_anything_screen_buffer_to_log(void))(void);
char (*rust_anything_get_partition_status(void))(const partition_t *);
const char *(*rust_anything_aff_part_aux(void))(unsigned int, const disk_t *, const partition_t *);
void (*rust_anything_aff_part_buffer(void))(unsigned int, const disk_t *, const partition_t *);
uint64_t (*rust_anything_atouint64(void))(const char *);
uint64_t (*rust_anything_ask_number_cli(void))(char **, uint64_t, uint64_t, uint64_t, const char *, const void *);
void (*rust_anything_log_CHS_from_LBA(void))(const disk_t *, uint64_t);

#endif /* BATCH116_RS_H */
