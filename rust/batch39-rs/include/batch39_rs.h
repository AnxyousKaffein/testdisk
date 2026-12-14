/* C API of the Rust port of `src/file_mxf.c` + `src/file_myo.c` + `src/file_mysql.c` + `src/file_nd2.c`. */
#ifndef BATCH39_RS_H
#define BATCH39_RS_H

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

extern const file_hint_t file_hint_mxf;
extern const file_hint_t file_hint_myo;
extern const file_hint_t file_hint_mysql;
extern const file_hint_t file_hint_nd2;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_mxf(void);
header_check_fn rust_anything_header_check_myo(void);
header_check_fn rust_anything_header_check_myisam(void);
header_check_fn rust_anything_header_check_mysql(void);
header_check_fn rust_anything_header_check_nd2(void);
data_check_fn rust_anything_data_check_mxf(void);
void rust_anything_register_header_check_mxf(file_stat_t *f);
void rust_anything_register_header_check_myo(file_stat_t *f);
void rust_anything_register_header_check_mysql(file_stat_t *f);
void rust_anything_register_header_check_nd2(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_mxf_obj;
extern const file_hint_t rust_anything_file_hint_myo_obj;
extern const file_hint_t rust_anything_file_hint_mysql_obj;
extern const file_hint_t rust_anything_file_hint_nd2_obj;

#endif /* BATCH39_RS_H */
