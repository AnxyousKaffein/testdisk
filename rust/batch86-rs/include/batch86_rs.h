/* C API of the Rust port of batch86 hints (afdesign/ahn/aif/als/amd/amr/apa/ape). */
#ifndef BATCH86_RS_H
#define BATCH86_RS_H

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

extern const file_hint_t file_hint_afdesign;
extern const file_hint_t file_hint_ahn;
extern const file_hint_t file_hint_aif;
extern const file_hint_t file_hint_als;
extern const file_hint_t file_hint_amd;
extern const file_hint_t file_hint_amr;
extern const file_hint_t file_hint_apa;
extern const file_hint_t file_hint_ape;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_afdesign(void);
header_check_fn rust_anything_header_check_ahn(void);
header_check_fn rust_anything_header_check_aif(void);
header_check_fn rust_anything_header_check_als(void);
header_check_fn rust_anything_header_check_amd(void);
header_check_fn rust_anything_header_check_amt(void);
header_check_fn rust_anything_header_check_amr(void);
header_check_fn rust_anything_header_check_apa(void);
header_check_fn rust_anything_header_check_ape(void);
data_check_fn rust_anything_data_check_amr(void);
file_check_fn rust_anything_file_check_als(void);
void rust_anything_register_header_check_afdesign(file_stat_t *f);
void rust_anything_register_header_check_ahn(file_stat_t *f);
void rust_anything_register_header_check_aif(file_stat_t *f);
void rust_anything_register_header_check_als(file_stat_t *f);
void rust_anything_register_header_check_amd(file_stat_t *f);
void rust_anything_register_header_check_amr(file_stat_t *f);
void rust_anything_register_header_check_apa(file_stat_t *f);
void rust_anything_register_header_check_ape(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_afdesign_obj;
extern const file_hint_t rust_anything_file_hint_ahn_obj;
extern const file_hint_t rust_anything_file_hint_aif_obj;
extern const file_hint_t rust_anything_file_hint_als_obj;
extern const file_hint_t rust_anything_file_hint_amd_obj;
extern const file_hint_t rust_anything_file_hint_amr_obj;
extern const file_hint_t rust_anything_file_hint_apa_obj;
extern const file_hint_t rust_anything_file_hint_ape_obj;

#endif /* BATCH86_RS_H */
