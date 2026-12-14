/* C API of the Rust port of batch121 (photorec). */
#ifndef BATCH121_RS_H
#define BATCH121_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
struct list_part_struct;
struct ph_param_rs;
struct ph_options_rs;
struct alloc_data_rs;
struct file_recovery_rs;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;
typedef struct list_part_struct list_part_t;

void (*rust_anything_file_block_log(void))(const struct file_recovery_rs *, unsigned int);
void (*rust_anything_del_search_space(void))(struct alloc_data_rs *, uint64_t, uint64_t);
void (*rust_anything_init_search_space(void))(struct alloc_data_rs *, const disk_t *, const partition_t *);
void (*rust_anything_free_list_search_space(void))(struct alloc_data_rs *);
unsigned int (*rust_anything_photorec_mkdir(void))(const char *, unsigned int);
int (*rust_anything_get_prev_file_header(void))(const struct alloc_data_rs *, struct alloc_data_rs **, uint64_t *);
void (*rust_anything_forget(void))(const struct alloc_data_rs *, struct alloc_data_rs *);
unsigned int (*rust_anything_remove_used_space(void))(disk_t *, const partition_t *, struct alloc_data_rs *);
void (*rust_anything_update_stats(void))(void *, struct alloc_data_rs *);
void (*rust_anything_write_stats_log(void))(const void *);
int (*rust_anything_sorfile_stat_ts(void))(const void *, const void *);
partition_t *(*rust_anything_new_whole_disk(void))(const disk_t *);
unsigned int (*rust_anything_find_blocksize(void))(const struct alloc_data_rs *, unsigned int, uint64_t *);
void (*rust_anything_update_blocksize(void))(unsigned int, struct alloc_data_rs *, uint64_t);
int (*rust_anything_file_finish_bf(void))(struct file_recovery_rs *, struct ph_param_rs *, struct alloc_data_rs *);
void (*rust_anything_file_recovery_aborted(void))(struct file_recovery_rs *, struct ph_param_rs *, struct alloc_data_rs *);
int (*rust_anything_file_finish2(void))(struct file_recovery_rs *, struct ph_param_rs *, int, struct alloc_data_rs *);
void (*rust_anything_info_list_search_space(void))(const struct alloc_data_rs *, const struct alloc_data_rs *, unsigned int, int, int);
void (*rust_anything_free_search_space(void))(struct alloc_data_rs *);
void (*rust_anything_set_filename(void))(struct file_recovery_rs *, struct ph_param_rs *);
uint64_t (*rust_anything_set_search_start(void))(struct ph_param_rs *, struct alloc_data_rs **, struct alloc_data_rs *);
void (*rust_anything_params_reset(void))(struct ph_param_rs *, const struct ph_options_rs *);
const char *(*rust_anything_status_to_name(void))(int);
void (*rust_anything_status_inc(void))(struct ph_param_rs *, const struct ph_options_rs *);
list_part_t *(*rust_anything_init_list_part(void))(disk_t *, const struct ph_options_rs *);
void (*rust_anything_file_block_append(void))(struct file_recovery_rs *, struct alloc_data_rs *, struct alloc_data_rs **, uint64_t *, unsigned int, unsigned int);
void (*rust_anything_file_block_truncate_and_move(void))(struct file_recovery_rs *, struct alloc_data_rs *, unsigned int, struct alloc_data_rs **, uint64_t *, unsigned char *);

#endif /* BATCH121_RS_H */
