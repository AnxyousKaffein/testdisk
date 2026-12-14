/* C API of the Rust port of `src/file_ext.c` + `src/file_ext2.c` + `src/file_fat.c` + `src/file_fbf.c`. */
#ifndef BATCH18_RS_H
#define BATCH18_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct file_hint_struct;
struct file_stat_struct;
struct file_recovery_struct;
typedef struct file_hint_struct file_hint_t;
typedef struct file_stat_struct file_stat_t;
typedef struct file_recovery_struct file_recovery_t;

extern const file_hint_t file_hint_ext2_sb;
extern const file_hint_t file_hint_ext2_fs;
extern const file_hint_t file_hint_fat;
extern const file_hint_t file_hint_fbf;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_rename_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_ext(void);
header_check_fn rust_anything_header_check_ext2_dir(void);
header_check_fn rust_anything_header_check_ext2(void);
header_check_fn rust_anything_header_check_fat(void);
header_check_fn rust_anything_header_check_fbf(void);
data_check_fn rust_anything_data_check_extdir(void);
file_rename_fn rust_anything_file_rename_ext(void);
file_rename_fn rust_anything_file_rename_extdir(void);
void rust_anything_register_header_check_ext(file_stat_t *f);
void rust_anything_register_header_check_ext2(file_stat_t *f);
void rust_anything_register_header_check_fat(file_stat_t *f);
void rust_anything_register_header_check_fbf(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_ext2_sb_obj;
extern const file_hint_t rust_anything_file_hint_ext2_fs_obj;
extern const file_hint_t rust_anything_file_hint_fat_obj;
extern const file_hint_t rust_anything_file_hint_fbf_obj;

#endif /* BATCH18_RS_H */
