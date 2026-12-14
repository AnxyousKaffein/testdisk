/* C API of the Rust port of batch92 core helpers. */
#ifndef BATCH92_RS_H
#define BATCH92_RS_H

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

unsigned int rust_anything_fat_sector_size(const void *h);
unsigned int rust_anything_get_dir_entries(const void *h);
unsigned int rust_anything_fat_sectors(const void *h);
unsigned int rust_anything_fat_get_cluster_from_entry(const void *e);
int rust_anything_is_fat_directory(const void *b);
unsigned int rust_anything_UCSle2str(char *to, const uint16_t *from, unsigned int len);
unsigned int rust_anything_str2UCSle(uint16_t *to, const char *from, unsigned int len);
int rust_anything_set_date(const char *p, long long at, long long mt);
int rust_anything_is_hpa_or_dco(const disk_t *disk);
int rust_anything_test_APFS(const void *sb, const partition_t *part);
int rust_anything_recover_netware(const disk_t *d, const void *nw, partition_t *p);
int rust_anything_check_netware(disk_t *d, partition_t *p);
int rust_anything_recover_ReFS(const disk_t *d, const void *h, partition_t *p);
int rust_anything_check_ReFS(disk_t *d, partition_t *p);
int rust_anything_recover_gfs2(const disk_t *d, const void *sb, partition_t *p, int dump);
int rust_anything_check_gfs2(disk_t *d, partition_t *p);
int rust_anything_recover_BeFS(const disk_t *d, const void *b, partition_t *p, int dump);
int rust_anything_check_BeFS(disk_t *d, partition_t *p);
int rust_anything_recover_VMFS(const disk_t *d, const void *sb, partition_t *p, int verbose, int dump);
int rust_anything_check_VMFS(disk_t *d, partition_t *p);
int rust_anything_recover_WBFS(const disk_t *d, const void *sb, partition_t *p, int verbose, int dump);
int rust_anything_check_WBFS(disk_t *d, partition_t *p);
void rust_anything_autoset_unit(disk_t *disk);
int rust_anything_interface_check_disk_capacity(disk_t *disk);
list_part_t *rust_anything_add_partition_cli(disk_t *d, list_part_t *l, char **cmd);
int rust_anything_write_clean_table(disk_t *disk);
int rust_anything_write_MBR_code(disk_t *disk);
void rust_anything_log_partition(const disk_t *d, const partition_t *p);
void rust_anything_log_all_partitions(const disk_t *d, const list_part_t *l);
void rust_anything_suspend_memory(void *cinfo);
int rust_anything_resume_memory(void *cinfo);

#endif /* BATCH92_RS_H */
