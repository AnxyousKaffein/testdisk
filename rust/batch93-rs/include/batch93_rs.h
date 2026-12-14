/* C API of the Rust port of batch93 core helpers. */
#ifndef BATCH93_RS_H
#define BATCH93_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
struct list_part_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;
typedef struct list_part_struct list_part_t;

typedef int (*rec5_fn)(const disk_t *, const void *, partition_t *, int, int);
typedef int (*chk2_fn)(disk_t *, partition_t *);
typedef int (*chk3_fn)(disk_t *, partition_t *, int);
rec5_fn rust_anything_recover_ZFS(void);
chk2_fn rust_anything_check_ZFS(void);
int (*rust_anything_test_f2fs(void))(const void *);
int (*rust_anything_recover_f2fs(void))(const disk_t *, const void *, partition_t *);
chk2_fn rust_anything_check_f2fs(void);
rec5_fn rust_anything_recover_APFS(void);
chk2_fn rust_anything_check_APFS(void);
rec5_fn rust_anything_recover_cramfs(void);
chk3_fn rust_anything_check_cramfs(void);
rec5_fn rust_anything_recover_LUKS(void);
chk2_fn rust_anything_check_LUKS(void);
int (*rust_anything_recover_HPFS(void))(const disk_t *, const void *, partition_t *, int);
chk3_fn rust_anything_check_HPFS(void);
void (*rust_anything_change_part_type_cli(void))(const disk_t *, partition_t *, char **);
int (*rust_anything_interface_superblock(void))(const disk_t *, const list_part_t *, char **);

#endif /* BATCH93_RS_H */
