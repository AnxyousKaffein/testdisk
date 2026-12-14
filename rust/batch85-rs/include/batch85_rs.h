/* C API of the Rust port of batch85 hints (1cd/3dm/3ds/7z/DB/ab/abr/acb). */
#ifndef BATCH85_RS_H
#define BATCH85_RS_H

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

extern const file_hint_t file_hint_1cd;
extern const file_hint_t file_hint_3dm;
extern const file_hint_t file_hint_3ds;
extern const file_hint_t file_hint_7z;
extern const file_hint_t file_hint_DB;
extern const file_hint_t file_hint_addressbook;
extern const file_hint_t file_hint_abr;
extern const file_hint_t file_hint_acb;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_1cd(void);
header_check_fn rust_anything_header_check_3dm(void);
header_check_fn rust_anything_header_check_3ds(void);
header_check_fn rust_anything_header_check_7z(void);
header_check_fn rust_anything_header_check_DB(void);
header_check_fn rust_anything_header_check_ab(void);
header_check_fn rust_anything_header_check_abr(void);
header_check_fn rust_anything_header_check_acb(void);
data_check_fn rust_anything_data_check_addressbook(void);
data_check_fn rust_anything_data_check_abr(void);
void rust_anything_register_header_check_1cd(file_stat_t *f);
void rust_anything_register_header_check_3dm(file_stat_t *f);
void rust_anything_register_header_check_3ds(file_stat_t *f);
void rust_anything_register_header_check_7z(file_stat_t *f);
void rust_anything_register_header_check_DB(file_stat_t *f);
void rust_anything_register_header_check_ab(file_stat_t *f);
void rust_anything_register_header_check_abr(file_stat_t *f);
void rust_anything_register_header_check_acb(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_1cd_obj;
extern const file_hint_t rust_anything_file_hint_3dm_obj;
extern const file_hint_t rust_anything_file_hint_3ds_obj;
extern const file_hint_t rust_anything_file_hint_7z_obj;
extern const file_hint_t rust_anything_file_hint_DB_obj;
extern const file_hint_t rust_anything_file_hint_ab_obj;
extern const file_hint_t rust_anything_file_hint_abr_obj;
extern const file_hint_t rust_anything_file_hint_acb_obj;

#endif /* BATCH85_RS_H */
