/* C API of the Rust port of `src/file_pcx.c` + `src/file_pdb.c` + `src/file_pds.c` + `src/file_pf.c`. */
#ifndef BATCH44_RS_H
#define BATCH44_RS_H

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

extern const file_hint_t file_hint_pcx;
extern const file_hint_t file_hint_pdb;
extern const file_hint_t file_hint_pds;
extern const file_hint_t file_hint_pf;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_rename_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_pcx(void);
header_check_fn rust_anything_header_check_pdb(void);
header_check_fn rust_anything_header_check_pds(void);
header_check_fn rust_anything_header_check_pf(void);
data_check_fn rust_anything_data_check_pdb81(void);
data_check_fn rust_anything_data_check_pdb82(void);
file_rename_fn rust_anything_file_rename_pf(void);
void rust_anything_register_header_check_pcx(file_stat_t *f);
void rust_anything_register_header_check_pdb(file_stat_t *f);
void rust_anything_register_header_check_pds(file_stat_t *f);
void rust_anything_register_header_check_pf(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_pcx_obj;
extern const file_hint_t rust_anything_file_hint_pdb_obj;
extern const file_hint_t rust_anything_file_hint_pds_obj;
extern const file_hint_t rust_anything_file_hint_pf_obj;

#endif /* BATCH44_RS_H */
