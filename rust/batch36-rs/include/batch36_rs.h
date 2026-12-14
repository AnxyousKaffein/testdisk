/* C API of the Rust port of `src/file_mfa.c` + `src/file_mfg.c` + `src/file_mft.c` + `src/file_mid.c`. */
#ifndef BATCH36_RS_H
#define BATCH36_RS_H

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

extern const file_hint_t file_hint_mfa;
extern const file_hint_t file_hint_mfg;
extern const file_hint_t file_hint_mft;
extern const file_hint_t file_hint_mid;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
typedef void (*file_rename_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_mfa(void);
header_check_fn rust_anything_header_check_mfg(void);
header_check_fn rust_anything_header_check_mft(void);
header_check_fn rust_anything_header_check_mid(void);
file_check_fn rust_anything_file_check_mfa(void);
file_check_fn rust_anything_file_check_mfg(void);
file_check_fn rust_anything_file_check_midi(void);
data_check_fn rust_anything_data_check_midi(void);
file_rename_fn rust_anything_file_rename_mft(void);
void rust_anything_register_header_check_mfa(file_stat_t *f);
void rust_anything_register_header_check_mfg(file_stat_t *f);
void rust_anything_register_header_check_mft(file_stat_t *f);
void rust_anything_register_header_check_mid(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_mfa_obj;
extern const file_hint_t rust_anything_file_hint_mfg_obj;
extern const file_hint_t rust_anything_file_hint_mft_obj;
extern const file_hint_t rust_anything_file_hint_mid_obj;

#endif /* BATCH36_RS_H */
