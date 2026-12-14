/* C API of the Rust port of batch118 (dir). */
#ifndef BATCH118_RS_H
#define BATCH118_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>
#include <stdio.h>
#include <time.h>

struct param_disk_struct;
struct partition_struct;
struct dir_data;
struct file_info;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;

void (*rust_anything_mode_string(void))(unsigned int, char *);
int (*rust_anything_set_datestr(void))(char *, size_t, time_t);
int (*rust_anything_dir_aff_log(void))(const struct dir_data *, const struct file_info *);
void (*rust_anything_log_list_file(void))(const disk_t *, const partition_t *, const struct dir_data *, const struct file_info *);
unsigned int (*rust_anything_delete_list_file(void))(struct file_info *);
int (*rust_anything_dir_whole_partition_log(void))(disk_t *, const partition_t *, struct dir_data *, unsigned long);
void (*rust_anything_dir_whole_partition_copy(void))(disk_t *, const partition_t *, struct dir_data *, unsigned long);
int (*rust_anything_filesort(void))(const void *, const void *);
int (*rust_anything_set_mode(void))(const char *, unsigned int);
char *(*rust_anything_gen_local_filename(void))(const char *);
char *(*rust_anything_mkdir_local(void))(const char *, const char *);
void (*rust_anything_mkdir_local_for_file(void))(const char *);
FILE *(*rust_anything_fopen_local(void))(char **, const char *, const char *);

#endif /* BATCH118_RS_H */
