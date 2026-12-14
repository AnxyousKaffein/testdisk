/* C API of the Rust port of batch87 hints (apple/ari/arj/asl/asm/au/axp/axx). */
#ifndef BATCH87_RS_H
#define BATCH87_RS_H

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

extern const file_hint_t file_hint_apple;
extern const file_hint_t file_hint_ari;
extern const file_hint_t file_hint_arj;
extern const file_hint_t file_hint_asl;
extern const file_hint_t file_hint_asm;
extern const file_hint_t file_hint_au;
extern const file_hint_t file_hint_axp;
extern const file_hint_t file_hint_axx;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_apple(void);
header_check_fn rust_anything_header_check_ari(void);
header_check_fn rust_anything_header_check_arj(void);
header_check_fn rust_anything_header_check_asl(void);
header_check_fn rust_anything_header_check_asm(void);
header_check_fn rust_anything_header_check_au(void);
header_check_fn rust_anything_header_check_axp(void);
header_check_fn rust_anything_header_check_axx(void);
data_check_fn rust_anything_data_check_axp(void);
file_check_fn rust_anything_file_check_arj(void);
file_check_fn rust_anything_file_check_asm(void);
file_check_fn rust_anything_file_check_axp(void);
file_check_fn rust_anything_file_check_axx(void);
void rust_anything_register_header_check_apple(file_stat_t *f);
void rust_anything_register_header_check_ari(file_stat_t *f);
void rust_anything_register_header_check_arj(file_stat_t *f);
void rust_anything_register_header_check_asl(file_stat_t *f);
void rust_anything_register_header_check_asm(file_stat_t *f);
void rust_anything_register_header_check_au(file_stat_t *f);
void rust_anything_register_header_check_axp(file_stat_t *f);
void rust_anything_register_header_check_axx(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_apple_obj;
extern const file_hint_t rust_anything_file_hint_ari_obj;
extern const file_hint_t rust_anything_file_hint_arj_obj;
extern const file_hint_t rust_anything_file_hint_asl_obj;
extern const file_hint_t rust_anything_file_hint_asm_obj;
extern const file_hint_t rust_anything_file_hint_au_obj;
extern const file_hint_t rust_anything_file_hint_axp_obj;
extern const file_hint_t rust_anything_file_hint_axx_obj;

#endif /* BATCH87_RS_H */
