/* C API of the Rust port of batch105 (analyse). */
#ifndef BATCH105_RS_H
#define BATCH105_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;

int (*rust_anything_search_NTFS_backup(void))(unsigned char *, disk_t *, partition_t *, int, int);
int (*rust_anything_search_HFS_backup(void))(unsigned char *, disk_t *, partition_t *, int, int);
int (*rust_anything_search_exFAT_backup(void))(unsigned char *, disk_t *, partition_t *);
int (*rust_anything_search_FAT_backup(void))(unsigned char *, disk_t *, partition_t *, int, int);
int (*rust_anything_search_type_0(void))(const unsigned char *, disk_t *, partition_t *, int, int);
int (*rust_anything_search_type_1(void))(const unsigned char *, disk_t *, partition_t *, int, int);
int (*rust_anything_search_type_2(void))(const unsigned char *, disk_t *, partition_t *, int, int);
int (*rust_anything_search_type_8(void))(unsigned char *, disk_t *, partition_t *, int, int);
int (*rust_anything_search_type_16(void))(unsigned char *, disk_t *, partition_t *, int, int);
int (*rust_anything_search_type_64(void))(unsigned char *, disk_t *, partition_t *, int, int);
int (*rust_anything_search_type_128(void))(unsigned char *, disk_t *, partition_t *, int, int);
int (*rust_anything_search_type_2048(void))(unsigned char *, disk_t *, partition_t *, int, int);
int (*rust_anything_check_linux(void))(disk_t *, partition_t *, int);

#endif /* BATCH105_RS_H */
