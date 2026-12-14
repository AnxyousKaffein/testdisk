/* C API of the Rust port of `src/file_ogg.c` + `src/file_pa.c` + `src/file_paf.c` + `src/file_pap.c`. */
#ifndef BATCH42_RS_H
#define BATCH42_RS_H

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

extern const file_hint_t file_hint_ogg;
extern const file_hint_t file_hint_pa;
extern const file_hint_t file_hint_paf;
extern const file_hint_t file_hint_pap;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_ogg(void);
typedef int (*aux_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery_new);
aux_check_fn rust_anything_header_check_ogg_aux(void);
header_check_fn rust_anything_header_check_pa(void);
header_check_fn rust_anything_header_check_paf(void);
header_check_fn rust_anything_header_check_pap(void);
data_check_fn rust_anything_data_check_ogg(void);
void rust_anything_register_header_check_ogg(file_stat_t *f);
void rust_anything_register_header_check_pa(file_stat_t *f);
void rust_anything_register_header_check_paf(file_stat_t *f);
void rust_anything_register_header_check_pap(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_ogg_obj;
extern const file_hint_t rust_anything_file_hint_pa_obj;
extern const file_hint_t rust_anything_file_hint_paf_obj;
extern const file_hint_t rust_anything_file_hint_pap_obj;

#endif /* BATCH42_RS_H */
