/* C API of the Rust port of batch90 hints (gif/journal/jsonlz4/lit/m2ts). */
#ifndef BATCH90_RS_H
#define BATCH90_RS_H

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

extern const file_hint_t file_hint_gif;
extern const file_hint_t file_hint_journal;
extern const file_hint_t file_hint_jsonlz4;
extern const file_hint_t file_hint_lit;
extern const file_hint_t file_hint_m2ts;
extern const file_hint_t file_hint_ts;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
typedef void (*file_rename_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_gif(void);
header_check_fn rust_anything_header_check_journal(void);
header_check_fn rust_anything_header_check_jsonlz4(void);
header_check_fn rust_anything_header_check_lit(void);
header_check_fn rust_anything_header_check_m2ts(void);
header_check_fn rust_anything_header_check_m2t(void);
data_check_fn rust_anything_data_check_gif(void);
data_check_fn rust_anything_data_check_gif2(void);
data_check_fn rust_anything_data_check_ts_188(void);
data_check_fn rust_anything_data_check_ts_192(void);
file_check_fn rust_anything_file_check_gif(void);
file_rename_fn rust_anything_file_rename_ts_188(void);
file_rename_fn rust_anything_file_rename_ts_192(void);
void rust_anything_register_header_check_gif(file_stat_t *f);
void rust_anything_register_header_check_journal(file_stat_t *f);
void rust_anything_register_header_check_jsonlz4(file_stat_t *f);
void rust_anything_register_header_check_lit(file_stat_t *f);
void rust_anything_register_header_check_m2ts(file_stat_t *f);
void rust_anything_register_header_check_ts(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_gif_obj;
extern const file_hint_t rust_anything_file_hint_journal_obj;
extern const file_hint_t rust_anything_file_hint_jsonlz4_obj;
extern const file_hint_t rust_anything_file_hint_lit_obj;
extern const file_hint_t rust_anything_file_hint_m2ts_obj;
extern const file_hint_t rust_anything_file_hint_ts_obj;

#endif /* BATCH90_RS_H */
