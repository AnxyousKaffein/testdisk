/* C API of the Rust port of `src/file_mcd.c` + `src/file_mdb.c` + `src/file_mdf.c` + `src/file_mdp.c`. */
#ifndef BATCH35_RS_H
#define BATCH35_RS_H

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

extern const file_hint_t file_hint_mcd;
extern const file_hint_t file_hint_mdb;
extern const file_hint_t file_hint_accdb;
extern const file_hint_t file_hint_mdf;
extern const file_hint_t file_hint_mdp;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
header_check_fn rust_anything_header_check_mcd(void);
header_check_fn rust_anything_header_check_mdb(void);
header_check_fn rust_anything_header_check_accdb(void);
header_check_fn rust_anything_header_check_mdf(void);
header_check_fn rust_anything_header_check_mdp(void);
void rust_anything_register_header_check_mcd(file_stat_t *f);
void rust_anything_register_header_check_mdb(file_stat_t *f);
void rust_anything_register_header_check_accdb(file_stat_t *f);
void rust_anything_register_header_check_mdf(file_stat_t *f);
void rust_anything_register_header_check_mdp(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_mcd_obj;
extern const file_hint_t rust_anything_file_hint_mdb_obj;
extern const file_hint_t rust_anything_file_hint_accdb_obj;
extern const file_hint_t rust_anything_file_hint_mdf_obj;
extern const file_hint_t rust_anything_file_hint_mdp_obj;

#endif /* BATCH35_RS_H */
