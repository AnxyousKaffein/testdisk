/* C API of the Rust port of `src/file_nk2.c` + `src/file_oci.c` + `src/file_one.c` + `src/file_orf.c`. */
#ifndef BATCH41_RS_H
#define BATCH41_RS_H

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

extern const file_hint_t file_hint_nk2;
extern const file_hint_t file_hint_oci;
extern const file_hint_t file_hint_one;
extern const file_hint_t file_hint_orf;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_nk2(void);
header_check_fn rust_anything_header_check_oci(void);
header_check_fn rust_anything_header_check_one(void);
header_check_fn rust_anything_header_check_orf_iirs(void);
header_check_fn rust_anything_header_check_orf_iiro(void);
file_check_fn rust_anything_file_check_nk2(void);
data_check_fn rust_anything_data_check_oci(void);
void rust_anything_register_header_check_nk2(file_stat_t *f);
void rust_anything_register_header_check_oci(file_stat_t *f);
void rust_anything_register_header_check_one(file_stat_t *f);
void rust_anything_register_header_check_orf(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_nk2_obj;
extern const file_hint_t rust_anything_file_hint_oci_obj;
extern const file_hint_t rust_anything_file_hint_one_obj;
extern const file_hint_t rust_anything_file_hint_orf_obj;

#endif /* BATCH41_RS_H */
