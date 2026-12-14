/* C API of the Rust port of batch129 (ntfs_io + ntfs_utl). */
#ifndef BATCH129_RS_H
#define BATCH129_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct ntfs_device_operations;
struct ntfs_device;

const struct ntfs_device_operations *(*rust_anything_ntfs_device_testdisk_io_ops(void))(void);
void *(*rust_anything_find_attribute(void))(unsigned int, void *);
void *(*rust_anything_find_first_attribute(void))(unsigned int, void *);
int (*rust_anything_utils_cluster_in_use(void))(void *, long long);

#endif /* BATCH129_RS_H */
